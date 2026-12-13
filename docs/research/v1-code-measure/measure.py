"""v1-final Rust 코드 실측. 사용: python3 -I measure.py <v1 루트> > out.json"""
import json
import os
import re
import sys
from collections import Counter, defaultdict

ROOT = sys.argv[1]

CITE = re.compile(
    r"#\d{2,4}\b|결정 ?\d+|티켓 ?\d+|티켓 0\d|restart \d\d|스펙|§ ?\d+|\b[SU]\d{1,2}\b|three-axes|스토리 ?\d+|codex-ds|구현 결정|워크플로 (티켓|§|관문)"
)
TAURI = re.compile(
    r"\btauri::|\bAppHandle\b|\bEmitter\b|\btauri_plugin_\w+|\bWebviewWindow\b|\bManager\b|#\[tauri::command\]"
)
OS_PATTERNS = {
    "libc": re.compile(r"\blibc::\w+"),
    "std::os::unix": re.compile(r"std::os::unix(::\w+)*"),
    "cfg(unix|macos)": re.compile(r"cfg\((all\()?(test, )?(unix|target_os = \"macos\")"),
    "portable_pty": re.compile(r"\bportable_pty\b"),
    "objc2": re.compile(r"\bobjc2\b"),
    "signal": re.compile(r"\bSIG(TERM|KILL|INT|HUP|CHLD|STOP|CONT|WINCH|USR1|USR2)\b"),
    "unix path": re.compile(r"\"(/bin/|/usr/|/tmp|/dev/|/private/|/Applications|/opt/)|Library/(Application Support|Caches|LaunchAgents|Logs)|\.zshrc|\.zprofile"),
}
LIBC_FN = re.compile(r"\blibc::(\w+)")
UNIX_EXT = re.compile(r"std::os::unix::(\w+(?:::\w+)?)")
COMMAND = re.compile(r"Command::new\(\s*\"([^\"]+)\"")
INCLUDE = re.compile(r"include_str!\(\s*\"([^\"]+)\"\s*\)")
READ_TS = re.compile(r"\.\./\.\./src/[\w/.-]+\.(ts|tsx)\b|\"[\w-]+\.tsx?\"")
PUB = re.compile(r"^\s*pub (fn|struct|enum|trait|type|const|static|mod|use)\b")
TEST_ATTR = re.compile(r"^\s*#\[(tokio::)?test\b")
IGNORE_ATTR = re.compile(r"^\s*#\[ignore")
CRATE_USE = re.compile(r"\bcrate::(\w+)")
CORE_USE = re.compile(r"\batelier_core::(\{[^}]*\}|\w+)", re.S)
ACP_USE = re.compile(r"\batelier_acp::(\{[^}]*\}|\w+)", re.S)


def crate_of(rel):
    if rel.startswith("crates/"):
        return rel.split("/")[1].replace("atelier-", "")
    return "app"


def kind_of(rel):
    parts = rel.split("/")
    if "tests" in parts[:3] or (len(parts) > 2 and parts[2] == "tests"):
        return "integration-test"
    if rel.endswith("/tests.rs") or rel.endswith("testkit.rs") or "/fakes/" in rel or "/bin/fake-" in rel:
        return "test-support"
    if rel.endswith("build.rs"):
        return "build"
    return "src"


def module_of(rel):
    parts = rel.split("/")
    if rel.startswith("crates/"):
        rest = parts[2:]
    else:
        rest = parts[1:]
    if rest[0] == "tests":
        return "tests/" + (rest[1].removesuffix(".rs") if len(rest) > 1 else "")
    if rest[0] == "src":
        rest = rest[1:]
    if rest[0] == "bin":
        return "bin/" + rest[1].removesuffix(".rs")
    if rest[0] == "mcp":
        return "mcp/" + rest[1].removesuffix(".rs") if len(rest) > 1 else "mcp"
    return rest[0].removesuffix(".rs")


def test_region(lines):
    """`#[cfg(test)]`(또는 cfg(all(test, ..))) 바로 뒤의 `mod x {` 블록 줄 번호 집합. rustfmt 들여쓰기로 끝을 찾는다."""
    inside = set()
    i = 0
    while i < len(lines):
        if re.match(r"^\s*#\[cfg\((all\()?test\b", lines[i]):
            j = i + 1
            while j < len(lines) and (lines[j].strip().startswith("#[") or not lines[j].strip()):
                j += 1
            m = re.match(r"^(\s*)(pub(\(\w+\))? )?mod \w+ \{\s*$", lines[j]) if j < len(lines) else None
            if m:
                indent = m.group(1)
                # 끝: 같은 들여쓰기의 다음 item 바로 앞의 `}`. raw string이 0열에 `}`를 둘 수 있어
                # 첫 `}`에서 멈추지 않는다.
                item = re.compile(r"^" + indent + r"(pub|fn|mod|use|impl|struct|enum|const|static|type|trait|macro_rules!|#\[|//)")
                k = j + 1
                last_close = None
                while k < len(lines):
                    if lines[k].rstrip() == indent + "}":
                        last_close = k
                    elif item.match(lines[k]) and last_close is not None:
                        break
                    k += 1
                end = last_close if last_close is not None else len(lines) - 1
                inside.update(range(i, end + 1))
                i = end + 1
                continue
        i += 1
    return inside


def names_in(group):
    group = group.strip()
    if group.startswith("{"):
        out = []
        for part in group.strip("{}").split(","):
            part = part.strip()
            if part:
                out.append(re.split(r"::|\s", part)[0])
        return out
    return [group]


def core_exports():
    """atelier-core lib.rs의 `pub use 모듈::{…}`에서 이름 → 모듈 표."""
    text = open(os.path.join(ROOT, "crates/atelier-core/src/lib.rs")).read()
    table = {}
    for m in re.finditer(r"pub use (\w+)::(\{[^}]*\}|\w+(?: as \w+)?);", text, re.S):
        mod = m.group(1)
        for part in m.group(2).strip("{}").split(","):
            part = part.strip()
            if not part:
                continue
            if " as " in part:
                part = part.split(" as ")[1]
            table[part.strip()] = mod
    for m in re.finditer(r"^pub (enum|type|struct|fn) (\w+)", text, re.M):
        table[m.group(2)] = "lib"
    return table


def analyze(path, rel):
    text = open(path, encoding="utf-8").read()
    lines = text.split("\n")
    if lines and lines[-1] == "":
        lines = lines[:-1]
    region = test_region(lines)
    kind = kind_of(rel)
    r = {
        "file": rel,
        "crate": crate_of(rel),
        "module": module_of(rel),
        "kind": kind,
        "lines": len(lines),
        "blank": 0,
        "comment": 0,
        "code": 0,
        "test_lines": 0,
        "tests": 0,
        "ignored": 0,
        "pub": 0,
        "cite": 0,
        "cite_lines": 0,
        "tauri": 0,
        "tauri_lines_nontest": 0,
        "os": Counter(),
        "libc_fns": Counter(),
        "unix_ext": Counter(),
        "commands": Counter(),
        "include_rs": [],
        "include_data": [],
        "reads_ts": 0,
        "crate_uses": Counter(),
    }
    test_file = kind != "src"
    for i, line in enumerate(lines):
        s = line.strip()
        in_test = test_file or i in region
        if in_test:
            r["test_lines"] += 1
        if not s:
            r["blank"] += 1
            continue
        is_comment = s.startswith("//")
        if is_comment:
            r["comment"] += 1
            n = len(CITE.findall(s))
            if n:
                r["cite"] += n
                r["cite_lines"] += 1
            continue
        r["code"] += 1
        if TEST_ATTR.match(line):
            r["tests"] += 1
        if IGNORE_ATTR.match(line):
            r["ignored"] += 1
        if not in_test and PUB.match(line):
            r["pub"] += 1
        if TAURI.search(line):
            r["tauri"] += 1
            if not in_test:
                r["tauri_lines_nontest"] += 1
        for name, pat in OS_PATTERNS.items():
            if pat.search(line):
                r["os"][name + (" (test)" if in_test else "")] += 1
        for f in LIBC_FN.findall(line):
            r["libc_fns"][f] += 1
        for f in UNIX_EXT.findall(line):
            r["unix_ext"][f] += 1
        for c in COMMAND.findall(line):
            r["commands"][c + (" (test)" if in_test else "")] += 1
        for inc in INCLUDE.findall(line):
            if re.search(r"\.(rs|toml|lock)$", inc) or inc.endswith("capabilities/default.json"):
                r["include_rs"].append(inc)
            else:
                r["include_data"].append(inc)
        if READ_TS.search(line) and ("read_to_string" in text and "CARGO_MANIFEST_DIR" in text):
            r["reads_ts"] += 1
        for m in CRATE_USE.findall(line):
            if not in_test:
                r["crate_uses"][m] += 1
    r["source_scan"] = bool(re.search(r"join\(\"src\"\)", text) and "read_dir" in text)
    # 크레이트 사이 의존: 시험 밖 코드만
    nontest = "\n".join(l for i, l in enumerate(lines) if not (test_file or i in region))
    r["core_names"] = sorted({n for g in CORE_USE.findall(nontest) for n in names_in(g)})
    r["acp_names"] = sorted({n for g in ACP_USE.findall(nontest) for n in names_in(g)})
    for k in ("os", "libc_fns", "unix_ext", "commands", "crate_uses"):
        r[k] = dict(r[k])
    return r


def main():
    out = []
    for base in ("crates", "src-tauri"):
        for d, _, fs in os.walk(os.path.join(ROOT, base)):
            for f in sorted(fs):
                if f.endswith(".rs"):
                    p = os.path.join(d, f)
                    out.append(analyze(p, os.path.relpath(p, ROOT)))
    json.dump({"files": out, "core_exports": core_exports()}, sys.stdout, ensure_ascii=False, indent=1)


main()
