// 주석에 티켓 번호, 결정 번호, 옛 버전 이야기가 있으면 실패한다.
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { extname } from "node:path";

const slash = /(?<!:)\/\/(.*)|^\s*\/?\*+(.*)/;
const hash = /(?:^|\s)#(.*)/;
const commentIn = {
  ".rs": slash,
  ".ts": slash,
  ".tsx": slash,
  ".js": slash,
  ".mjs": slash,
  ".css": slash,
  ".toml": hash,
  ".yml": hash,
  ".yaml": hash,
};

const banned = [
  ["티켓 번호", /(?<![\w&/])#\d+/],
  ["이 저장소의 티켓", /Broco98\/atelier\/(issues|pull)\//],
  ["결정 번호", /결정\s*\d+/],
  ["옛 버전 이야기", /(?<![\w/.])v1(?![\w.])/],
];

const files = execFileSync(
  "git",
  ["ls-files", "-z", "--cached", "--others", "--exclude-standard"],
  { encoding: "utf8" },
)
  .split("\0")
  .filter((file) => commentIn[extname(file)] && existsSync(file));

let found = 0;
for (const file of files) {
  const lines = readFileSync(file, "utf8").split("\n");
  for (const [index, line] of lines.entries()) {
    const match = commentIn[extname(file)].exec(line);
    const comment = match?.slice(1).find((text) => text !== undefined);
    if (!comment) continue;
    for (const [what, pattern] of banned) {
      if (!pattern.test(comment)) continue;
      console.error(`${file}:${index + 1} ${what}: ${line.trim()}`);
      found += 1;
    }
  }
}

if (found > 0) {
  console.error(
    "\n주석에는 코드만 봐서는 모를 까닭만 쓴다. docs/agents/code.md",
  );
  process.exit(1);
}
