# 아틀리에

내 코드 저장소들과 그 위에서 하는 작업을 agent와 대화하며 다루는 개인용 macOS 앱.

지금은 v2를 처음부터 만드는 중이고, 아직 설치해서 쓸 수 없다. 쓸 수 있는 v1은 [Releases](https://github.com/Broco98/atelier/releases)에, 그 코드는 `v1-final` 태그에 있다.

- 말: [`GLOSSARY.md`](GLOSSARY.md)
- 구조와 순서: [전체 설계](https://github.com/Broco98/atelier/issues/689)
- 코드 규칙: [`docs/agents/code.md`](docs/agents/code.md)

## 개발

Rust(rustup), Node 24, pnpm이 필요하다.

```sh
pnpm install
pnpm verify                          # 모든 검사. CI와 같다
pnpm dev                             # desktop

cargo run -p atelier-cli -- daemon       # 데몬
cargo run -p atelier-cli -- call hello   # 다른 터미널에서
```

개발 빌드의 데이터는 `~/.atelier-v2-dev`에 있다. `ATELIER_DATA_DIR`로 바꿀 수 있다.
