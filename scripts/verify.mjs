// 로컬과 CI가 함께 쓰는 검사. 처음 실패한 곳에서 멈춘다.
import { spawnSync } from "node:child_process";

const steps = [
  ["Rust 형식", "cargo fmt --all --check"],
  ["TypeScript 형식과 lint", "pnpm exec biome ci --error-on-warnings ."],
  ["주석", "node scripts/check-comments.mjs"],
  // Tauri가 컴파일할 때 화면의 결과물을 읽으므로 Rust보다 먼저 만든다.
  ["화면 타입과 빌드", "pnpm --filter @atelier/desktop build"],
  ["화면 시험", "pnpm --filter @atelier/desktop test"],
  [
    "Rust lint",
    "cargo clippy --workspace --all-targets --locked -- -D warnings",
  ],
  ["Rust 시험과 TypeScript 타입", "cargo test --workspace --locked --quiet"],
];

const seconds = (since) => ((performance.now() - since) / 1000).toFixed(1);
const begin = performance.now();

for (const [name, command] of steps) {
  console.log(`\n▶ ${name}`);
  const start = performance.now();
  const { status } = spawnSync(command, { shell: true, stdio: "inherit" });
  if (status !== 0) {
    console.error(`\n✗ ${name} (${command})`);
    process.exit(1);
  }
  console.log(`✓ ${name} ${seconds(start)}초`);
}
console.log(`\n모두 통과했습니다. ${seconds(begin)}초`);
