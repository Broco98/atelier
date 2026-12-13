"""measure.py의 JSON을 표로. 사용: python3 -I report.py out.json"""
import json
import sys
from collections import Counter, defaultdict

data = json.load(open(sys.argv[1]))
files = data["files"]
exports = data["core_exports"]

CRATES = ["core", "acp", "cli", "test-bridge", "app"]


def agg(rows):
    a = Counter()
    for r in rows:
        for k in ("lines", "code", "comment", "blank", "test_lines", "tests", "ignored", "pub", "cite", "cite_lines", "tauri", "tauri_lines_nontest"):
            a[k] += r[k]
        a["files"] += 1
    return a


print("## 1. 크레이트별 합계\n")
print("| 크레이트 | 파일 | 전체 줄 | 코드 | 주석 | 시험 줄(인라인+tests/+지원) | `#[test]` | 인용 수(줄) |")
print("|---|---:|---:|---:|---:|---:|---:|---:|")
tot = Counter()
for c in CRATES:
    a = agg([r for r in files if r["crate"] == c])
    tot += a
    print(f"| {c} | {a['files']} | {a['lines']:,} | {a['code']:,} | {a['comment']:,} | {a['test_lines']:,} | {a['tests']:,} | {a['cite']:,} ({a['cite_lines']:,}) |")
print(f"| **합** | {tot['files']} | {tot['lines']:,} | {tot['code']:,} | {tot['comment']:,} | {tot['test_lines']:,} | {tot['tests']:,} | {tot['cite']:,} ({tot['cite_lines']:,}) |")

print("\n## 2. 모듈별(시험 줄 제외한 제품 코드 기준)\n")
for c in CRATES:
    print(f"\n### {c}\n")
    print("| 모듈 | 파일 | 전체 줄 | 제품 줄 | 그중 주석 | `pub` 항목 | 시험 줄 | `#[test]` | 인용 | tauri 줄(제품) | OS 표식 |")
    print("|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|")
    groups = defaultdict(list)
    for r in files:
        if r["crate"] == c:
            key = r["module"] if r["kind"] in ("src", "test-support", "build") else "tests/*"
            if r["kind"] == "test-support" and not key.startswith("bin/"):
                key = key  # 같은 모듈에 묶되 표시
            groups[key].append(r)
    for key in sorted(groups, key=lambda k: -sum(r["lines"] for r in groups[k])):
        rows = groups[key]
        a = agg(rows)
        prod = a["lines"] - a["test_lines"]
        prod_comment = 0
        os_c = Counter()
        for r in rows:
            for k, v in r["os"].items():
                if "(test)" not in k:
                    os_c[k] += v
        kinds = {r["kind"] for r in rows}
        label = key + (" †" if kinds == {"test-support"} else "")
        os_s = ", ".join(f"{k} {v}" for k, v in os_c.most_common()) or ""
        # 제품 줄 중 주석: 대략 — 파일 전체 주석 비율로 나누지 않고 직접 셈이 없어 전체 주석을 적는다
        print(f"| {label} | {len(rows)} | {a['lines']:,} | {prod:,} | {a['comment']:,} | {a['pub']} | {a['test_lines']:,} | {a['tests']} | {a['cite']} | {a['tauri_lines_nontest']} | {os_s} |")

print("\n## 3. atelier-core 공개 API를 누가 쓰나\n")
by_mod = defaultdict(set)
for name, mod in exports.items():
    by_mod[mod].add(name)
print(f"core가 다시 내보내는 이름: {len(exports)}개, 모듈 {len(by_mod)}곳\n")
use = defaultdict(lambda: defaultdict(set))
for r in files:
    if r["crate"] == "core":
        continue
    for n in r["core_names"]:
        mod = exports.get(n, "?" + n)
        use[mod][r["crate"]].add(n)
print("| core 모듈 | 내보낸 이름 | acp | cli | test-bridge | app |")
print("|---|---:|---|---|---|---|")
for mod in sorted(set(by_mod) | set(use), key=lambda m: m):
    cells = []
    for c in ("acp", "cli", "test-bridge", "app"):
        ns = use[mod].get(c, set())
        cells.append(str(len(ns)) if ns else "")
    print(f"| {mod} | {len(by_mod.get(mod, []))} | " + " | ".join(cells) + " |")

print("\n## 4. atelier-acp 공개 API를 누가 쓰나\n")
acp_use = defaultdict(set)
for r in files:
    if r["crate"] != "acp":
        for n in r["acp_names"]:
            acp_use[n].add(r["file"])
for n in sorted(acp_use):
    print(f"- `{n}`: " + ", ".join(sorted(acp_use[n])))

print("\n## 5. app 크레이트: 파일별 tauri 의존과 서로의 의존\n")
print("| 파일 | 제품 줄 | tauri 줄(제품) | 쓰는 crate:: 모듈 | core 이름 | acp 이름 |")
print("|---|---:|---:|---|---:|---:|")
for r in sorted((r for r in files if r["crate"] == "app" and r["kind"] == "src"), key=lambda r: r["file"]):
    prod = r["lines"] - r["test_lines"]
    cu = ", ".join(sorted(r["crate_uses"]))
    print(f"| {r['file'].removeprefix('src-tauri/src/')} | {prod:,} | {r['tauri_lines_nontest']} | {cu} | {len(r['core_names'])} | {len(r['acp_names'])} |")

print("\n## 6. OS 전용 코드\n")
print("### libc 함수 (파일별)\n")
for r in files:
    if r["libc_fns"]:
        print(f"- {r['file']}: " + ", ".join(f"{k}×{v}" for k, v in sorted(r["libc_fns"].items(), key=lambda kv: -kv[1])))
print("\n### std::os::unix 확장 (파일별)\n")
for r in files:
    if r["unix_ext"]:
        print(f"- {r['file']}: " + ", ".join(f"{k}×{v}" for k, v in sorted(r["unix_ext"].items())))
print("\n### 외부 명령 `Command::new(\"…\")` (파일별)\n")
for r in files:
    if r["commands"]:
        print(f"- {r['file']}: " + ", ".join(f"{k}×{v}" for k, v in sorted(r["commands"].items())))
print("\n### 그 밖의 표식 (파일별, 시험 포함)\n")
for r in files:
    rest = {k: v for k, v in r["os"].items() if not k.startswith("libc") and not k.startswith("std::os::unix")}
    if rest:
        print(f"- {r['file']}: " + ", ".join(f"{k}×{v}" for k, v in sorted(rest.items())))

print("\n## 7. 소스 글자를 읽는 시험\n")
print("### Rust가 Rust 소스 · 매니페스트를 `include_str!`로 읽는 곳\n")
n_rs = 0
for r in files:
    if r["include_rs"]:
        n_rs += len(r["include_rs"])
        c = Counter(r["include_rs"])
        print(f"- {r['file']} ({len(r['include_rs'])}): " + ", ".join(f"`{k}`" + (f"×{v}" if v > 1 else "") for k, v in sorted(c.items())))
print(f"\n합: {n_rs}곳, 파일 {sum(1 for r in files if r['include_rs'])}개")
print("\n### 폴더째 소스를 훑는 곳\n")
for r in files:
    if r["source_scan"]:
        print(f"- {r['file']}")
print("\n### Rust 시험이 프런트엔드 TS 소스를 읽는 곳\n")
for r in files:
    if r["reads_ts"]:
        print(f"- {r['file']} ({r['reads_ts']}줄)")
print("\n### 데이터 · fixture를 싣는 include_str (정상 사용, 참고)\n")
for r in files:
    if r["include_data"]:
        print(f"- {r['file']}: {len(r['include_data'])}개")

print("\n## 8. 인용 주석 분포 (파일 상위 25)\n")
print("| 파일 | 인용 수 | 인용 줄 | 주석 줄 | 전체 줄 |")
print("|---|---:|---:|---:|---:|")
for r in sorted(files, key=lambda r: -r["cite"])[:25]:
    print(f"| {r['file']} | {r['cite']} | {r['cite_lines']} | {r['comment']} | {r['lines']} |")
