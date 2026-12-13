# 코드 탐색기를 받치는 기술 — 조사

> 티켓 [#668](https://github.com/Broco98/atelier/issues/668) · 지도 [#663](https://github.com/Broco98/atelier/issues/663)
> 조사일 2026-12-13. 판과 날짜는 이날 npm 레지스트리 · crates.io API · GitHub API에서 읽은 값이다.
> 이 문서는 사실과 선택지만 적는다. 결정은 뒤의 grilling 티켓(#678 등)이 내린다.

## 요약

- **편집기 둘의 무게가 대여섯 배 다르다.** Monaco 0.58.0은 peek · sticky scroll · 미니맵 · 개요 빠른 열기를 들고 오지만, 탐색 기능만 골라 담아도 처음 받는 JS가 3.3MB(gzip 856KB)이고 워커가 따로 332KB다. CodeMirror 6은 TS · Rust 문법을 넣어 496KB(168KB)다. 대신 미니맵 · sticky scroll · 개요 · peek을 직접 짓는다. (esbuild 0.28.1, 2026-12-13 측정, 1.3)
- **WKWebView에는 EditContext가 없다.** 그래서 Monaco는 예전 textarea 입력 길로 돌고, 그 길의 Safari 버그(#5390 · #4796)가 열려 있다. CodeMirror에도 WebKit 이슈가 열려 있다(#1809 큰 선택이 느림, #1403 한국어 Enter). 입력 버그는 읽기 전용이면 덜 걸린다. WebKit 판은 macOS 판에 묶인다. (1.4)
- **LSP 클라이언트는 셋이고 모두 전송을 갈아 끼울 수 있다.** Monaco 내장 `lsp`(0.55+, 스스로 alpha라 함), monaco-languageclient 11.1.0(CodinGame의 monaco-vscode-api 41 위에서만 돈다), 공식 `@codemirror/lsp-client` 6.3.2(documentSymbol · workspace/symbol은 없고 `request()`로 보탠다)다. LSP 라이브러리 없이 데몬의 답을 편집기 provider에 바로 꽂아도 된다. (1.5)
- **LSP 3.18(2026-06-04)은 "one server serves one tool"이다.** 클라이언트 여럿이 서버 하나를 나누려면 데몬이 LSP 클라이언트가 돼 동기화 · 요청 ID · 취소를 쥐어야 한다. Lapce와 Zed 원격 모드가 이 모양이다. 날 JSON-RPC를 넘기려면 Tauri 이벤트가 아니라 채널(순서 보장)을 쓴다. localhost WebSocket은 CSP · Origin 검사가 필요하고, WKWebView에서 되는지는 확인하지 못했다. (2.1–2.2)
- **Rust 쪽 LSP 크레이트는 얇다.** 타입은 `gen-lsp-types` 0.11(rust-analyzer가 쓴다)이고, `lsp-types` 0.97은 2024년에 멈췄다. 클라이언트용으로 만든 것은 `async-lsp` 0.2.4 정도이고, Zed · Helix · Lapce는 클라이언트를 직접 짰다. (2.3)
- **TypeScript 서버가 갈린다.** TS 7(2026-07)에는 `tsserver`가 없고 `tsc --lsp --stdio`가 있다. `typescript-language-server`는 `typescript@6`을 요구한다. (2.4)
- **LSP 없이는 tree-sitter 0.27.2가 중심이다.** 개요는 정확하고, 정의 · 참조는 이름 맞추기다. GitHub도 이 방식이다(파일 10만 개 미만 저장소). tree-sitter-rust의 `tags.scm`은 참조로 호출만 잡는다. ctags는 정의만 주고 GPL이다. SCIP는 리비전 단위 일괄 색인이라 증분이 없다. stack-graphs는 2025-09에 archived됐다. (3장)
- **데몬 부품.** 걷기는 `ignore` 0.4.35(병렬 걷기, 0.4.30부터 감시용 `IncrementalIgnore`), 검색은 ripgrep 16의 `grep-*` 크레이트(문서가 빈약하다) 또는 `rg` 바이너리(VS Code의 방식), 감시는 `notify` 9.0.0(FSEvents. 이름 바꾸기 짝이 없고 `Rescan`을 받아 다시 걸어야 한다. v1의 debouncer-mini 0.7 → 0.8은 깨지는 변경), 빠른 열기는 `nucleo` · `frizbee`다. (4장)
- **트리는 가상화해야 한다.** v1이 WebKit에서 잰 값으로, 가상화 없는 트리 행은 2천 행 0.3초, 2만 행 11초가 걸렸다. VS Code 탐색기는 보이는 행만 그리고 자식은 펼칠 때 읽는다. (4.1)
- **v1에서 옮길 만한 것.** 파일 읽기 답 갈래와 두 겹 경로 가드, 트리 규칙, 감시 판정(Rust 약 2.5K줄, 시험 포함)과 화면의 무효화 합치기 · 안내 카드는 편집기와 상관없이 옮길 만하다. @pierre/diffs 보기 코드는 그 라이브러리를 남길 때만 쓴다. (v1 절)

## 질문별 발견

### 1. 에디터 · 뷰어 컴포넌트

#### 1.1 후보

- **Monaco Editor 0.58.0** (2026-11-23, MIT). VS Code 소스에서 그대로 뽑아낸 편집기다. README는 "generated straight from VS Code's sources with some shims around services"라고 한다. VS Code 확장은 돌지 않고, 모바일 브라우저는 지원하지 않는다고 FAQ에 적혀 있다. [monaco README](https://github.com/microsoft/monaco-editor/blob/v0.58.0/README.md)
  - 0.53부터 AMD 빌드는 지원하지 않는다(당분간 싣기만 한다). ESM 빌드를 번들러로 쓴다. 0.55에서 자체 LSP 클라이언트(`lsp` 이름공간)가 들어왔다. 0.56에서 기능 · 언어를 하나씩 고르는 진입점(`monaco-editor/editor`, `monaco-editor/features/<기능>/register`, `monaco-editor/languages/definitions/<언어>/register`)이 생겼다. [CHANGELOG](https://github.com/microsoft/monaco-editor/blob/v0.58.0/CHANGELOG.md)
  - 구문 강조는 Monarch 토크나이저다. TextMate 문법은 기본으로 지원하지 않는다고 FAQ가 말한다. Shiki를 Monaco에 붙이는 `@shikijs/monaco` 4.6.1이 있다. [README FAQ](https://github.com/microsoft/monaco-editor/blob/v0.58.0/README.md), [npm @shikijs/monaco](https://www.npmjs.com/package/@shikijs/monaco)
- **CodeMirror 6.** 패키지 묶음이다. 이날 판은 `@codemirror/view` 6.44.3(2026-12-10), `@codemirror/state` 6.7.6, `@codemirror/language` 6.13.1, `@codemirror/search` 6.7.3, `@codemirror/lsp-client` 6.3.2(2026-12-10)이고, 모두 MIT다. [npm](https://www.npmjs.com/package/@codemirror/view)
  - 개발 저장소는 GitHub에서 `code.haverbeke.berlin`으로 옮겼다. GitHub의 `codemirror/dev`는 2026-04에 archived됐고 README 첫 줄이 "This repository has moved to https://code.haverbeke.berlin/codemirror/dev"다. 이슈도 거기서 받는다. [codemirror/dev](https://github.com/codemirror/dev)
  - 구문 강조는 Lezer 증분 파서다. 언어마다 `@codemirror/lang-*` 패키지가 있다.
- **@pierre/diffs 1.7.3** (2026-12-08, Apache-2.0) + **Shiki 4.6.1**. v1이 쓰던 것이다(v1은 1.5.2). README가 말하는 정체는 "diff and file rendering library"다. 편집기가 아니라 렌더러다. [npm README](https://www.npmjs.com/package/@pierre/diffs)
  - 1.7.3 타입 선언에는 토큰 단위 상호작용(`onTokenClick` · `onTokenEnter` · `onTokenLeave`, 줄 번호와 글자 범위를 넘긴다)이 있다. 찾기 패널(`search` 모듈)과 편집 모듈(`edit` · `editor`)도 들어 있다. 정의 이동이나 LSP는 없다. (`@pierre/diffs@1.7.3`의 `dist/managers/InteractionManager.d.ts`, `dist/search/index.d.ts`, `dist/edit/index.d.ts`)
- **@codingame/monaco-vscode-api 41.0.0** (2026-12-01, MIT). Monaco의 "standalone" 서비스를 VS Code의 실제 서비스로 갈아 끼운다. README는 "integrate full VSCode functionality into your monaco-editor"라고 한다. 뒤의 `monaco-languageclient`가 이 위에 선다. [README](https://github.com/CodinGame/monaco-vscode-api)
- 이름만 둔다: Ace(`ace-builds` 1.45.2, BSD-3-Clause). VS Code 수준의 탐색 기능을 받칠 이유가 위 후보보다 약해 깊이 보지 않았다.

#### 1.2 읽기 전용 탐색 기능 비교

| 기능 | Monaco 0.58.0 | CodeMirror 6 | @pierre/diffs 1.7.3 |
|---|---|---|---|
| 읽기 전용 | `readOnly` · `domReadOnly` 옵션 (`monaco.d.ts`) | `EditorState.readOnly` 패싯(명령이 스스로 꺼진다)과 `EditorView.editable` 패싯(`contenteditable`을 안 단다)이 따로 있다 (`@codemirror/state`, `@codemirror/view`의 `index.d.ts`) | 본래 보기 전용 |
| 접기 | 내장(`folding` 옵션, 들여쓰기 기준 또는 `registerFoldingRangeProvider`) | `foldGutter` + 언어의 구문 트리 기반 접기(`foldService`) | 없음(diff 덩이 펼치기만) |
| 미니맵 | 내장(`minimap` 옵션) | 공식 없음. 제3자 `@replit/codemirror-minimap` 0.5.2, 마지막 배포 2023-12-12 | 없음 |
| 찾기(파일 안) | 내장 찾기 위젯(`features/find`) | `@codemirror/search` 패널 | `search` 모듈 |
| 붙박이 스크롤(sticky scroll) | 내장(`stickyScroll`) | 공식 없음 | 없음 |
| 정의 이동 · peek | 내장(`gotoSymbol`, `referenceSearch`의 peek 위젯). 단, 다른 파일로 가려면 앱이 `registerEditorOpener`를 달아야 하고, peek가 그 파일을 보이려면 그 URI의 모델이 미리 있어야 한다(아래 1.5) | `@codemirror/lsp-client`의 `jumpToDefinition` · `findReferences`(참조 패널). 다른 파일은 앱이 `Workspace.displayFile`을 구현해 연다 | `onTokenClick`으로 앱이 직접 짓는다 |
| 문서 심볼 · 개요 | `quickOutline`(⌘⇧O) · `registerDocumentSymbolProvider` | 내장 없음. 패널(`showPanel`)로 앱이 짓는다 | 없음 |
| hover | `registerHoverProvider` | `hoverTooltip` | `onTokenEnter`로 앱이 짓는다 |
| 의미 토큰 | `registerDocumentSemanticTokensProvider` | 없음 | 없음 |
| 큰 파일 | `largeFileOptimizations`(기본 켬, 메모리를 먹는 기능을 끈다) | 보이는 곳과 그 언저리만 그린다(System Guide "Viewport"). 수백만 줄 예제가 있고, 파서는 일하는 양에 상한이 있어 멀리 내리면 강조가 멈췄다가 따라온다 | 가상화 틀(`Virtualizer`) + 워커 풀 강조. v1은 강조 상한을 2만 줄로 뒀다 |

출처: Monaco는 `monaco-editor@0.58.0`의 `monaco.d.ts`(옵션 · `registerEditorOpener` · `register*Provider`)와 `esm/vs/features/` 목록. CodeMirror는 [System Guide](https://codemirror.net/docs/guide/), [million-line 예제](https://codemirror.net/examples/million/), `@codemirror/*`의 `index.d.ts`. @pierre/diffs는 위 1.1의 파일들.

정리하면 Monaco는 VS Code의 편집기 기능(peek · sticky scroll · 미니맵 · 개요 빠른 열기)을 거의 그대로 들고 온다. 탐색기 바깥의 것(파일 트리 · 저장소 검색 보기 · 탭 · 개요 보기)은 VS Code에서 workbench 쪽이라 Monaco의 기능 목록(`esm/vs/features/`)에 없다. monaco-vscode-api README도 Monaco가 기본으로 "simplified versions of the VSCode services"를 쓴다고 한다. CodeMirror는 줄 번호 · 접기 · 찾기 · hover 같은 바탕만 주고 나머지는 확장으로 짓는다. @pierre/diffs는 "잘 그리는 보기"이고 탐색은 모두 앱이 얹는다.

#### 1.3 번들 크기 (직접 잰 값)

잰 방법: 2026-12-13에 npm에서 받은 패키지(`--ignore-scripts`)를 이 저장소가 이미 쓰는 esbuild 0.28.1로 묶었다. `--bundle --minify --format=esm --splitting`, React는 바깥으로 뺐다. "처음 받는 JS"는 진입 파일이 정적 import로 끌어오는 청크의 합이고, 동적 import(지연 로드)는 뺐다. gzip은 레벨 9다. 실제 Vite 빌드의 값과는 다를 수 있다.

| 묶음 | 처음 받는 JS (gzip) | 그 밖 |
|---|---|---|
| Monaco 전부(`monaco-editor`) | 4,021KB (1,036KB) | 지연 청크까지 JS 4,489KB(1,195KB). 진입 CSS 175KB, codicon 글꼴 151KB |
| Monaco 탐색 기능만 골라 담음¹ | 3,332KB (856KB) | CSS 233KB(36KB), codicon 글꼴 151KB |
| ↑ + Monaco 내장 LSP 클라이언트 | 4,044KB (1,039KB) | 이 클라이언트는 편집기 기여(contrib) 전부를 import해, 고른 효과가 사라진다 |
| Monaco `editor.worker` (별도 워커) | 332KB (98KB) | `editor.worker.start`를 묶은 값. 언어 서비스 워커(TS 등)는 따로다 |
| CodeMirror 읽기 전용 묶음, 언어 없음² | 295KB (96KB) | CSS는 JS 안에서 주입한다 |
| ↑ + TypeScript · Rust 언어 | 496KB (168KB) | `@lezer/rust` 81KB, `@lezer/javascript` 76KB |
| ↑ + `@codemirror/lsp-client` | 609KB (205KB) | |
| `codemirror` basicSetup + TS · Rust | 578KB (194KB) | |
| `@pierre/diffs/react` (File · Virtualizer · WorkerPoolContext) | 261KB (73KB) | 언어 문법 · 테마는 지연 청크다. 모두 합치면 489개 파일 11,043KB(2,244KB)이고 그중 `@shikijs/langs`가 7,842KB, `@shikijs/themes`가 1,298KB다 |

¹ `monaco-editor/editor` + features `find · folding · gotoSymbol · referenceSearch · hover · quickOutline · documentSymbols · stickyScroll · wordHighlighter · bracketMatching · contextmenu · clipboard · links · gotoLine · semanticTokens` + 언어 정의 `typescript · rust`.
² `@codemirror/view` · `state` · `language` · `search`로 줄 번호 · 접기 · 강조 · 괄호 짝 · 찾기 · 선택 일치 강조. 판은 `monaco-editor@0.58.0`, `@codemirror/view@6.44.3`, `@codemirror/state@6.7.6`, `@codemirror/language@6.13.1`, `@codemirror/search@6.7.3`, `@codemirror/lsp-client@6.3.2`, `@codemirror/lang-javascript@6.2.5`, `@codemirror/lang-rust@6.0.2`, `@pierre/diffs@1.7.3`, `shiki@4.6.1`.

데스크톱 앱이라 네트워크로 받는 값은 아니다. 다만 앱 번들 크기와 첫 파싱 · 실행 시간에 든다. v1은 강조 라이브러리를 코드 보기 청크로 떼어 첫 로드에 붙지 않게 했다(`code-view-chunk.test.ts`, v1 결정 35).

#### 1.4 Tauri webview(WKWebView) 호환

- Tauri는 macOS에서 OS에 딸린 WKWebView를 쓴다. WebKit 판은 macOS 판에 묶여 OS 업데이트로만 오른다. [Tauri — Webview Versions](https://v2.tauri.app/reference/webview-versions/)
- **EditContext.** Chromium은 121부터 지원하고 Safari · Firefox는 지원하지 않는다(실험 기능). [MDN browser-compat-data `api/EditContext.json`](https://github.com/mdn/browser-compat-data/blob/main/api/EditContext.json) Monaco는 0.53부터 EditContext 길을 갖췄지만, EditContext가 없는 Safari · WKWebView에서는 예전 textarea 입력 길로 돈다(#5390 본문). 아래 Monaco 이슈들이 그 길의 버그다.
- **Monaco의 열린 WebKit 이슈** (2026-12-13 기준 open):
  - [#5390](https://github.com/microsoft/monaco-editor/issues/5390) (2026-07): Safari/WKWebView의 textarea 길에서 거꾸로 고른 선택 위에 친 첫 글자가 사라진다.
  - [#4796](https://github.com/microsoft/monaco-editor/issues/4796) (2024-12): Safari에서 중국어 IME로 칠 때 줄이 위아래로 뛴다.
  - [#5563](https://github.com/microsoft/monaco-editor/issues/5563) (2026-10): Safari 27 · iOS WKWebView에서 배경 토크나이저가 예외를 던진다. 페이지에 비표준 `requestIdleCallback` 심이 있을 때다.
  - [#2205](https://github.com/microsoft/monaco-editor/issues/2205) (2020-10): Mac Catalyst 앱의 WKWebView에서 스크롤 · 복사 · 붙여넣기가 안 된다.
  - 앞의 둘은 입력 문제라 읽기 전용 탐색에는 덜 걸린다. 다만 찾기 상자 · 앞으로 붙일 편집에는 걸린다.
- **CodeMirror의 열린 WebKit 이슈** (새 트래커 API, 2026-12-13 기준 open):
  - [#1809](https://code.haverbeke.berlin/codemirror/dev/issues/1809) (2026-12-08): 강조된 줄 위에서 큰 선택을 늘리면 WebKit에서 느리다. 읽기 전용에서도 선택은 하므로 걸릴 수 있다.
  - [#1403](https://code.haverbeke.berlin/codemirror/dev/issues/1403) (2024-07): Safari에서 한국어를 친 뒤 Enter를 누르면 줄바꿈이 두 번 들어간다. 편집할 때만 걸린다.
  - Tauri에서 보고된 스크롤 튐 회귀(6.39.x)는 하루 만에 고쳐졌다. [GitHub #1673](https://github.com/codemirror/dev/issues/1673) (2026-02-12 열림, 2026-02-13 닫힘)
  - 첫 페이지는 지원 브라우저를 "up from Internet Explorer 11 (with some polyfills)"로 적는다. Safari를 따로 적지는 않는다. [codemirror.net](https://codemirror.net/)
- **v1이 WKWebView에서 겪은 것** (`v1-final` 기준):
  - 모듈 워커와 WASM은 빌드된 앱(`tauri://localhost`, 프로덕션 번들)에서 떴다. v1 스펙 [#439](https://github.com/Broco98/atelier/issues/439)의 관문 G1이 통과했다. Monaco의 워커도 같은 길을 탈 것으로 보이지만 직접 확인하지는 않았다.
  - Shiki의 기본 JS 정규식 엔진은 WKWebView에서 첫 강조가 시간 제한을 넘겨 토큰이 틀렸다. 그래서 WASM 엔진(`shiki-wasm`)을 썼다. (`src/features/code/HighlightedCode.tsx`, v1 "사실 12")
  - `@pierre/diffs`의 거터 도구(`enableGutterUtility`)는 WebKit을 죽이는 이슈(#1184)가 열려 있어 껐다. (같은 파일)
  - 가상화하지 않은 트리 행을 펼칠 때 WebKit에서 2천 행 0.3초, 5천 행 1초, 2만 행 11초가 걸렸다. (#439 S26, `crates/atelier-core/src/worktree.rs`의 `FOLDER_LIMIT` 주석)
  - asset 프로토콜 범위는 점으로 시작하는 이름(`.github` 등)을 `**`로 건너지 않는다. (`src/features/code/CodeView.tsx`의 `outsideAssetScope`, v1 G4)

#### 1.5 에디터 쪽 LSP 클라이언트

- **Monaco 내장 `lsp`** (0.55부터, 0.56에서 타입이 붙은 클라이언트 · 전송 API를 내보냄).
  - `MonacoLspClient(transport)`를 쓴다. 전송은 `WebSocketTransport` · `createTransportToWorker` · `createTransportToIFrame`이고, `IMessageTransport`(`send` · `setListener` · `state`)를 직접 구현해도 된다. (`monaco-editor@0.58.0`의 `esm/external/monaco-lsp-client/out/index.d.ts`)
  - 소스의 기능 어댑터는 definition · declaration · typeDefinition · implementation · references · hover · documentSymbol · documentHighlight · documentLink · foldingRange · semanticTokens · inlayHints · selectionRange · completion · signatureHelp · rename · formatting · codeAction · codeLens · diagnostics다. workspace/symbol · callHierarchy 어댑터는 없다. [monaco-lsp-client/src/adapters/languageFeatures](https://github.com/microsoft/monaco-editor/tree/main/monaco-lsp-client/src/adapters/languageFeatures)
  - README가 "This package is in alpha stage and might contain many bugs"라고 한다. [monaco-lsp-client/README.md](https://github.com/microsoft/monaco-editor/blob/main/monaco-lsp-client/README.md)
- **monaco-languageclient 11.1.0** (TypeFox, 2026-12-11, MIT).
  - 의존이 `@codingame/monaco-vscode-api ^41`, `vscode-languageclient ~12.0.0`, `vscode-languageserver-protocol ~3.18.7`, `vscode-ws-jsonrpc ~4.1.0`이다. `monaco-editor` 대신 `@codingame/monaco-vscode-editor-api`를 쓴다. 즉 stock Monaco가 아니라 VS Code 서비스를 덧씌운 Monaco 위에서 돈다. [npm 레지스트리 메타데이터](https://registry.npmjs.org/monaco-languageclient/11.1.0), [README](https://github.com/TypeFox/monaco-languageclient)
  - 같은 저장소의 `vscode-ws-jsonrpc`가 WebSocket 위 JSON-RPC 양끝을 준다.
- **@codemirror/lsp-client 6.3.2** (공식, 첫 번호 판 6.0.0이 2025-07-02, MIT).
  - `Transport`는 `send(message: string)` · `subscribe(handler)` · `unsubscribe(handler)` 셋뿐이다. README는 "Responsibility for how to actually talk to the server, how to connect and to handle disconnects are left to the code that implements the transport"라고 한다. [README](https://www.npmjs.com/package/@codemirror/lsp-client)
  - 기능은 completion · hover · formatting · rename · signatureHelp · 정의 · 선언 · 타입 정의 · 구현으로 이동 · findReferences · diagnostics다. 번들된 코드에서 `documentSymbol` · `workspace/symbol` · `semanticTokens` · `foldingRange` · `callHierarchy`는 쓰지 않는다. 대신 `LSPClient.request(method, params)`로 아무 요청이나 보낼 수 있다. (`@codemirror/lsp-client@6.3.2`의 `dist/index.d.ts` · `dist/index.js`)
  - 다른 파일을 열어 보이는 일은 앱이 `Workspace.displayFile(uri)`로 구현한다.
- **에디터 API에 직접 꽂기.** LSP 클라이언트 라이브러리 없이도 된다. 데몬이 답을 주면 Monaco는 `languages.register{Definition,Reference,Hover,DocumentSymbol,FoldingRange,DocumentSemanticTokens}Provider`로 꽂는다. CodeMirror는 `hoverTooltip` · `showPanel` · 명령으로 꽂는다. 이때 답의 출처는 LSP여도 되고 tree-sitter여도 된다(3장).
- **Monaco standalone의 다른 파일 문제.** standalone Monaco의 `ITextModelService`는 `InMemoryTextModelService`이고, 없는 모델을 부르면 `'Model not found'`를 던진다. 그래서 peek 정의 · 참조 위젯이 다른 파일 내용을 보이려면 앱이 데몬에서 그 파일을 받아 `editor.createModel(value, lang, uri)`로 먼저 세워 둬야 한다. 다른 파일로 "가는" 것은 `registerEditorOpener`로 앱이 받는다. 등록하지 않으면 "the default behavior is to do nothing for models other than the currently attached one"이다. (`monaco-editor@0.58.0`의 `esm/vs/editor/common/services/inMemoryTextModelService.js`, `esm/vs/editor/standalone/browser/standaloneServices.js`, `monaco.d.ts`)

### 2. 데몬이 LSP 서버를 띄우고 클라이언트까지 중계하는 방식

#### 2.1 LSP 스펙이 정한 것

- **지금 판은 3.18이다.** 스펙 사이트 목차가 "3.18 (Current)", "3.19 (Upcoming)", "3.17 (Previous)"를 든다. 3.18 변경 기록의 날짜는 "3.18.0 (06/04/2026)"이다(3.17.0이 "05/10/2022"인 것으로 보아 월/일 순, 즉 2026-06-04). [LSP 3.18 specification](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.18/specification/), [`_data/specifications.yml` (gh-pages)](https://github.com/microsoft/language-server-protocol/blob/gh-pages/_data/specifications.yml)
- **틀.** 메시지는 헤더와 내용이다. `Content-Length`는 꼭 있어야 하고, `Content-Type` 기본은 `application/vscode-jsonrpc; charset=utf-8`이다. 내용은 JSON-RPC 2.0이고 인코딩은 utf-8만 된다. (같은 문서, Base Protocol)
- **전송.** 스펙은 서버가 명령줄 인자로 통로를 고르게 하라고 권한다. stdio, `--pipe`(Windows 이름 있는 파이프, Linux/Mac 소켓 파일), `--socket`/`--port`, node-ipc(Node 전용)다. 클라이언트는 `--clientProcessId`를 넘겨, 편집기 프로세스가 죽으면 서버가 스스로 끝나게 한다. (같은 문서, Implementation Considerations)
- **서버 하나에 도구 하나.** "The protocol currently assumes that one server serves one tool. There is currently no support… to share one server between different tools". (같은 문서)
- **순서와 취소.** 응답은 요청과 "roughly the same order"로 온다. 취소한 요청도 서버가 응답을 돌려보내야 한다. 오류 코드는 RequestCancelled −32800, ContentModified −32801, ServerCancelled −32802다. (같은 문서)

#### 2.2 중계의 세 모양

**(a) 데몬이 서버와 stdio로 말하고, 날 JSON-RPC를 웹뷰까지 넘긴다.** 길은 데몬 → Unix socket → Tauri Rust 프로세스 → 웹뷰다.

- Tauri 이벤트는 이 일에 맞지 않는다. 문서가 "The event system is not designed for low latency or high throughput situations"라고 하고, 실음은 늘 JSON 문자열이다. [Tauri — Calling the Frontend from Rust](https://v2.tauri.app/develop/calling-frontend/)
- Tauri 채널이 맞다. "Channels are designed to be fast and deliver ordered data". Tauri는 채널을 "child process output and WebSocket messages" 같은 흐름에 안에서 쓴다. 메시지마다 번호가 붙어 `onmessage`가 늘 같은 순서로 받는다. `InvokeResponseBody::Raw`는 JS에서 ArrayBuffer로 온다. 처리량 수치는 문서에 없다. (같은 문서, [docs.rs `tauri::ipc::Channel` 2.13.1](https://docs.rs/tauri/2.13.1/tauri/ipc/struct.Channel.html))
- 클라이언트 라이브러리는 이미 전송을 갈아 끼우게 돼 있다(1.5). `@codemirror/lsp-client`의 `Transport` 주석은 "Messages should contain only the JSON messages, no LSP headers"라고 한다. 그러니 중계는 `Content-Length` 틀을 한 번 벗기고 JSON 문자열만 넘기면 된다. (`@codemirror/lsp-client@6.3.2`의 `dist/index.d.ts` `Transport` 주석) monaco-languageclient 밑의 `vscode-languageclient`는 `MessageTransports {reader, writer}`를 받는다. Monaco 내장 클라이언트는 `IMessageTransport`를 받는다.
- 이 모양에서는 웹뷰의 클라이언트가 문서 동기화(`didOpen` · `didChange`)와 요청 ID를 쥔다. "서버 하나에 도구 하나"이므로, 창이나 클라이언트가 여럿이면 그만큼 서버가 따로 있어야 한다. 중간에서 섞어 주는 것이 없다면 그렇다.

**(b) 데몬이 localhost WebSocket을 열고, 웹뷰가 곧장 붙는다.**

- Tauri는 CSP를 정해 둘 때만 그것을 강제한다. 정해 두면 `connect-src`가 WebSocket URL을 허용해야 한다. CSP3는 connect-src가 WebSocket 연결도 다룬다고 한다. [Tauri — CSP](https://v2.tauri.app/security/csp/), [W3C CSP3](https://www.w3.org/TR/CSP3/)
- Tauri 설정 문서의 `useHttpsScheme` 설명: Windows · Android의 기본 출처는 `http://<scheme>.localhost`다. https로 바꾸면 "will NOT allow mixed content when trying to fetch http endpoints"이고, 그것은 "will not match the behavior of the `<scheme>://localhost` protocols used on macOS and Linux"다. macOS의 `tauri://localhost`가 http 끝점에 닿는다는 뜻으로 읽힌다. `ws://127.0.0.1`을 여는 것까지는 확인하지 못했다(직접 시험하지 않음). [Tauri — Configuration](https://v2.tauri.app/reference/config/)
- localhost 소켓에는 다른 로컬 프로세스나 브라우저 페이지도 붙을 수 있다. RFC 6455는 서버가 "SHOULD verify the |Origin| field"라고 한다. [RFC 6455 §10.2](https://www.rfc-editor.org/rfc/rfc6455#section-10.2)
- `tauri-plugin-websocket`은 "a WebSocket connection using a Rust client in JavaScript"다. 결국 길에 Rust IPC가 다시 들어간다. [Tauri — WebSocket plugin](https://v2.tauri.app/plugin/websocket/)

**(c) 데몬이 LSP 클라이언트가 되고, 클라이언트에는 더 높은 요청을 내준다.**

- 프로토콜에 공유가 없으니, 창 · 클라이언트 여럿이 서버 하나를 함께 쓰려면 데몬이 문서 동기화를 쥐고, 요청 ID를 바꿔 달고, 취소를 모아 돌려보내야 한다. (스펙의 "one server serves one tool"에서 나오는 추론)
- 수명: 데몬 PID를 `--clientProcessId`로 넘기고, 핸들이 사라지면 서버를 죽인다(아래 Zed · Helix가 그렇게 한다).
- 서버 쪽 공유 기능이 있는 곳도 있다. gopls는 `-remote=auto` 데몬 모드가 있고, 클라이언트가 그 데몬의 "the cache, the memory, and the fate"를 나눈다. 문서는 "this feature is new"라고 한다. [gopls daemon](https://go.dev/gopls/daemon)

**이미 있는 편집기들은 어떻게 나누는가.**

- **VS Code.** 언어 클라이언트는 "a normal VS Code extension"이고 서버는 따로인 프로세스다. 확장은 extension host에서 돈다. extension host는 로컬 Node, 웹, 또는 작업공간 옆 원격("in a container or a remote location")일 수 있다. 즉 LSP 클라이언트는 UI가 아니라 서버 옆에 있다. [Language Server Extension Guide](https://code.visualstudio.com/api/language-extensions/language-server-extension-guide), [Extension Host](https://code.visualstudio.com/api/advanced-topics/extension-host)
- **Zed** (@e67381a). `crates/lsp/src/lsp.rs`의 `LanguageServer::new`가 stdin/stdout/stderr를 파이프로 서버를 띄우고 `kill_on_drop(true)`를 건다. 요청 future가 버려지면 `$/cancelRequest`를 보낸다. `crates/project/src/lsp_store.rs`의 `LspStoreMode`는 `Local`(ssh 호스트 · collab 호스트)과 `Remote`(collab 손님)로 나뉜다. Remote에서는 타입 붙은 protobuf 요청이 위 호스트로 간다. 모양 (c)다. [zed-industries/zed](https://github.com/zed-industries/zed/blob/e67381a8/crates/lsp/src/lsp.rs)
- **Helix** (@ffcec2e). `helix-lsp/src/client.rs`의 `Client::start`가 tokio `Command`로 stdio를 파이프하고 `kill_on_drop`을 건다. `Registry`에 `restart_server` · `stop`이 있다. 모두 한 프로세스 안이다. [helix-editor/helix](https://github.com/helix-editor/helix/blob/ffcec2e/helix-lsp/src/client.rs)
- **Lapce가 계획한 데몬과 가장 닮았다** (@fbd06b3, 마지막 배포 v0.4.6, 2026-01-21). 따로인 `lapce-proxy` 프로세스가 UI와 stdio로 말한다. 그 프로세스가 버퍼 · 터미널 · 감시 · LSP(`plugin/lsp.rs`가 서버를 띄운다)를 쥔다. UI는 `ProxyRequest::GetHover` · `GetReferences` · `GetDefinition` · `GetDocumentSymbols` · `GetWorkspaceSymbols` 같은 타입 붙은 요청을 보낸다. [`lapce-rpc/src/proxy.rs`](https://github.com/lapce/lapce/blob/fbd06b3/lapce-rpc/src/proxy.rs)

#### 2.3 크레이트 · 중계 도구

| 이름 | 최신(날짜) | 하는 일 | 상태 |
|---|---|---|---|
| `lsp-types` | 0.97.0 (2024-06-04) | 타입만 | 멈춤(저장소 마지막 push 2024-07). 3.18 이전 |
| `gen-lsp-types` | 0.11.0 (2026-07-28) | 3.18 메타모델에서 생성한 타입 | 활발. rust-analyzer가 `lsp-types = { version = "0.11.0", package = "gen-lsp-types" }`로 쓴다 ([`crates/rust-analyzer/Cargo.toml`](https://github.com/rust-lang/rust-analyzer/blob/master/crates/rust-analyzer/Cargo.toml)) |
| `lsp-server` | 0.10.0 (2026-07-16) | 서버 쪽 뼈대. "synchronous crossbeam-channel based API" | 활발 |
| `tower-lsp` | 0.20.0 (2023-08-11) | 서버 프레임워크 | 잠듦(저장소 마지막 push 2024-08) |
| `tower-lsp-server` | 0.23.0 (2025-12-07), 0.24.0-rc.1 (2026-09-11) | "A community fork of tower-lsp" | 활발 |
| `async-lsp` | 0.2.4 (2026-04-24) | tower 기반. "can be used to build both Language Server and Language Client". 예제에 rust-analyzer를 띄우는 클라이언트(`client_builder.rs`)와 중계 미들웨어(`inspector.rs`)가 있다 | 활발. 다만 `lsp-types ^0.95`에 묶여 있다 |
| `lsp-ws-proxy` | 0.8.0 (2021-09-01) | WebSocket↔stdio 중계 바이너리. 기본으로 0.0.0.0:9999에서 듣고, 연결마다 서버 프로세스를 하나 띄운다 | 사실상 손을 놓음(저장소 마지막 push 2023-06) |
| `vscode-ws-jsonrpc` (npm) | 4.1.0 (2026-12-11) | WebSocket reader/writer와 Node 쪽 `createServerProcess` · `forward` 중계 | TypeFox/monaco-languageclient 안에서 활발 |
| `vscode-languageclient` (npm) | 12.0.0 (2026-11-27) | VS Code 언어 클라이언트. monaco-languageclient의 바탕 | 활발 |

출처는 crates.io API · npm 레지스트리 · 각 저장소의 GitHub API 값이다. Rust 크레이트 가운데 클라이언트로 쓰라고 만든 것은 `async-lsp`뿐이고, 위 편집기들은 모두 클라이언트 코드를 직접 짰다(출처들에서 이끈 추론이다). Zed는 git 갈래, Lapce는 제 갈래, Helix는 들여온 사본으로 lsp-types를 각자 쥔다.

#### 2.4 서버 얻기 (macOS)

- **rust-analyzer**: `rustup component add rust-analyzer`, `brew install rust-analyzer`, 또는 배포 바이너리. 최신 태그 2026-12-07. [rust-analyzer book — binary](https://rust-analyzer.github.io/book/rust_analyzer_binary.html)
- **TypeScript는 따로 다뤄야 한다.**
  - npm `typescript` 최신은 7.0.2(2026-07-08)이고 bin은 `tsc` 하나뿐이다. `tsserver`가 없다. [npm 레지스트리](https://registry.npmjs.org/typescript)
  - `typescript-language-server` 6.1.0(2026-11-12)은 tsserver를 감싼다. README는 `typescript@6`을 함께 깔라고 하고, TS 7이 "will include the LSP implementation and will hopefully supersede this project"라고 한다. [typescript-language-server](https://github.com/typescript-language-server/typescript-language-server)
  - TS 7은 `tsc --lsp --stdio`로 제 LSP 서버를 낸다("only stdio is supported"). [microsoft/typescript-go `cmd/tsc`](https://github.com/microsoft/typescript-go/tree/9cb19ed/cmd/tsc)
  - 그래서 typescript-language-server를 쓰려면 `typescript@6`을 묶어 두고, 아니면 TS 7의 LSP를 띄운다.
- **Pyright**: `npm install -g pyright`(Node 필요)로 `pyright-langserver`를 얻는다. 최신 1.1.414(2026-09-09). **basedpyright**: 문서는 PyPI(`uv tool install basedpyright`)를 권하고 `basedpyright-langserver`를 준다. npm 1.40.2(2026-10-04). [basedpyright docs](https://docs.basedpyright.com/latest/installation/command-line-and-language-server/)
- **gopls**: `go install golang.org/x/tools/gopls@latest`. "only the two most recent major Go releases"만 지원한다. 최신 v0.25.0(2026-12-04). [gopls](https://go.dev/gopls/)
- 서버들의 메모리 수치는 공식 출처에서 찾지 못했다.

### 3. LSP 없이 심볼 · 정의 이동

#### 3.1 tree-sitter (tags · outline 쿼리)

- **판.** `tree-sitter` · `tree-sitter-tags` · `tree-sitter-highlight` 크레이트는 모두 0.27.2(2026-11-07, MIT)다. npm `web-tree-sitter`도 0.27.2다. [crates.io tree-sitter-tags](https://crates.io/crates/tree-sitter-tags)
- **tags 쿼리.** 각 문법의 `queries/tags.scm`이 `@definition.<종류>` · `@reference.<종류>`로 이름(`@name`)을 잡는다. 종류는 class · function · interface · method · module, call · class · implementation 등이다. 공식 문서는 GitHub의 검색 기반 코드 탐색을 "a notable application"으로 든다. [Code Navigation Systems (v0.27.2)](https://github.com/tree-sitter/tree-sitter/blob/v0.27.2/docs/src/4-code-navigation.md)
- **`tree-sitter-tags` 크레이트가 하는 일.** `TagsConfiguration::new(language, tags_query, locals_query)`로 세우고, `generate_tags()`가 파일 하나를 처음부터 파싱해 `Tag`(바이트 · 줄 범위, 정의인가, 종류, 문서 주석)를 낸다. 범위 판정은 선택인 `locals.scm`뿐이다. 그것도 같은 파일 안 지역 정의로 풀리는 참조를 걸러 내는 데만 쓴다. [`crates/tags/src/tags.rs` @ v0.27.2](https://github.com/tree-sitter/tree-sitter/blob/v0.27.2/crates/tags/src/tags.rs)
- **증분 파싱.** 기반 `tree-sitter` 크레이트의 기능이다. 트리를 고친 뒤 옛 트리를 주고 다시 파싱한다. [Advanced Parsing](https://github.com/tree-sitter/tree-sitter/blob/v0.27.2/docs/src/using-parsers/3-advanced-parsing.md)
- **`tags.scm`이 있는 문법** (각 저장소 기본 가지, GitHub contents API로 확인):
  - 있다: rust · typescript · python · javascript · go · java · c · cpp · ruby · c-sharp · php.
  - 없다: bash · json · css · html.
  - `locals.scm`은 typescript · javascript · ruby만 있다.
  - TypeScript는 JavaScript의 `tags.scm`을 이어 붙여 쓴다(`tree-sitter.json`). [tree-sitter-typescript](https://github.com/tree-sitter/tree-sitter-typescript)
- **덮는 범위가 얇다.** tree-sitter-rust의 `tags.scm`은 참조로 함수 호출 · 메서드 호출 · 매크로 호출 · `impl` 대상만 잡는다. 타입 · 필드 · 변수 참조는 없다. 그래서 "참조 찾기"는 대부분의 쓰임을 놓친다. [tree-sitter-rust/queries/tags.scm](https://github.com/tree-sitter/tree-sitter-rust/blob/master/queries/tags.scm)
- **실제로 쓰는 곳.**
  - GitHub: "Code navigation uses the open source tree-sitter library", "searches all definitions and references across a repository to find entities with a given name". 활성 가지와 파일 10만 개 미만 저장소에서만 된다. [GitHub Docs — Navigating code on GitHub](https://github.com/github/docs/blob/main/content/repositories/working-with-files/using-files/navigating-code-on-github.md)
  - Zed: 개요를 `outline.scm`(`@name` · `@item` · `@context` 등)으로 짓는다. [Zed docs — languages](https://github.com/zed-industries/zed/blob/main/docs/src/extensions/languages.md)
  - Helix: `tags.scm`이 있는 언어에 문서 · 작업공간 심볼 고르기를 LSP 없이 준다. [Helix book — tags](https://github.com/helix-editor/helix/blob/master/book/src/guides/tags.md)
- **한계 (출처가 말하는 것).**
  - GitHub의 2024년 이전 문서는 정밀 탐색이 "can give more accurate results, especially when a repository contains multiple methods or functions with the same name"라고 했다. 검색 기반은 이름 맞추기라 같은 이름이 여럿이면 갈린다는 뜻이다. (github/docs 같은 파일의 옛 판)
  - Sourcegraph는 검색 기반 탐색이 "uses symbol extraction and text-search heuristics rather than resolving the program's types and dependencies"이고, 결과가 "can refer to unrelated same-named symbols"라고 한다. [Sourcegraph — search-based code navigation](https://sourcegraph.com/docs/code-navigation/search-based-code-navigation)
- **강조에도 쓸 수 있다.** `tree-sitter-highlight`는 `highlights.scm` · `injections.scm` · `locals.scm`을 쓰고, 문서는 "is now used on GitHub.com for highlighting"라고 한다. 테마 매핑은 쓰는 쪽 몫이다. Shiki(TextMate) 테마는 그대로 옮겨지지 않는다. [Syntax Highlighting (v0.27.2)](https://github.com/tree-sitter/tree-sitter/blob/v0.27.2/docs/src/3-syntax-highlighting.md)

#### 3.2 Universal Ctags

- v6.2.1(2025-10-25). `main/parsers_p.h`에 파서 항목이 약 160개다. 하위 파서 포함이라 "언어 수"와 같지 않다. Rust · TypeScript · Python · Go · Kotlin · JavaScript가 있고 Swift는 찾지 못했다. [releases](https://github.com/universal-ctags/ctags/releases)
- `--output-format=json`은 JSON Lines(`name` · `path` · `pattern` · `kind` · `scope`)를 내는데, libjansson과 함께 빌드한 실행 파일일 때만이다. [`docs/man/ctags-json-output.5.rst` @ v6.2.1](https://github.com/universal-ctags/ctags/blob/v6.2.1/docs/man/ctags-json-output.5.rst)
- 참조 태그(`--extras=+r`)는 "new and limited to specific areas of specific languages"다. 사실상 정의만 준다. 증분 모드는 없고 파일마다 다시 돌린다. [`docs/man/ctags.1.rst` @ v6.2.1](https://github.com/universal-ctags/ctags/blob/v6.2.1/docs/man/ctags.1.rst)
- 라이선스는 GPL-2.0-or-later다. GNU FAQ는 파이프 · 소켓 · 명령줄 인자로 주고받는 두 프로그램은 보통 따로인 프로그램으로 보고, GPL 프로그램을 "alongside your proprietary system"으로 배포할 수 있다고 한다. 그러니 바이너리를 같이 싣고 띄우는 것은 대개 aggregation이다. 그래도 그 바이너리의 소스 제공 의무는 남는다. 데몬에 링크하면 aggregation이 아니다. 이 앱에 맞는지는 법적 판단이라 여기서 확정하지 않는다. [GPL FAQ — MereAggregation](https://www.gnu.org/licenses/gpl-faq.html#MereAggregation)

#### 3.3 SCIP · LSIF

- **SCIP.** "language-agnostic protocol for indexing source code"다. protobuf 스키마(`Index` · `Document` · `Occurrence` · `SymbolInformation` · `Relationship` · `Package`)로 정의 이동 · 참조 · 구현 찾기를 담는다. 저장소는 2026년 `sourcegraph`에서 새 조직 `scip-code`로 옮겼고, 옛 URL은 넘겨준다. [scip-code/scip](https://github.com/scip-code/scip)
- **Rust 소비자.** `scip` 크레이트 0.10.0(2026-09-03, Apache-2.0, `bindings/rust`)이 있다. [crates.io scip](https://crates.io/crates/scip)
- **설계 의도.** "transmission format… not meant as a storage format for querying"이다. "Ease of writing consumers"는 목표가 아니라고 적혀 있어, 데몬이 제 조회 표를 지어야 한다. 인덱서 쪽 파일 단위 증분은 목표로만 적혀 있다. LSIF는 Sourcegraph에서 "fully deprecated and removed"됐다. [`docs/DESIGN.md`](https://github.com/scip-code/scip/blob/main/docs/DESIGN.md)
- **인덱서** (2026-12-13 기준 최신 판 · 날짜, 모두 archived 아님):

  | 인덱서 | 판 · 날짜 | 비고 |
  |---|---|---|
  | scip-typescript | v0.6.2, 2026-11-10 | README에 메모리 부족 절이 있다 |
  | scip-python | v0.6.8, 2026-10-22 | Pyright 갈래. Node 힙 8GB가 필요할 수 있다 |
  | scip-java (Java · Scala · Kotlin) | v0.14.2, 2026-11-12 | |
  | scip-go | v0.2.10, 2026-11-20 | |
  | scip-clang | v0.4.3, 2026-11-24 | "Beta". `compile_commands.json`이 필요하다 |
  | rust-analyzer | 매주 배포(2026-12-07) | 내장 `scip` 하위 명령. `scip-rust`는 그 얇은 포장이다 |

- **색인 비용.** 프로젝트 전체에 CLI를 돌려 `index.scip`을 얻는 일괄 작업이다. Sourcegraph는 업로드가 "that project's code at a particular revision"을 기술한다고 하고, 가까운 커밋의 색인을 위치 변환으로 다시 쓰되 "Changed lines may not translate"라고 한다. 증분 · 감시 모드를 내세우는 인덱서는 찾지 못했다. [Sourcegraph — precise code navigation](https://sourcegraph.com/docs/code-navigation/precise-code-navigation)
- **LSIF.** Microsoft 스펙은 0.6.0에 멈춰 있다. Sourcegraph의 `lsif-go`는 archived(마지막 push 2023-09-26)다. rust-analyzer에는 아직 `lsif` 명령이 있다.

#### 3.4 stack-graphs

- `github/stack-graphs`는 archived다. 마지막 push가 2025-09-09이고 README는 "no longer supported or updated by GitHub"라며 갈래를 떠 가라고 한다. 마지막 크레이트는 `stack-graphs` 0.14.1 · `tree-sitter-stack-graphs` 0.10.0(둘 다 2024-12-13)이다. [github/stack-graphs](https://github.com/github/stack-graphs)
- 규칙이 있던 언어는 Java · JavaScript · Python · TypeScript다.
- GitHub는 2024-12-04 문서 커밋 "Unship precise code navigation (#52258)"로 정밀 탐색을 내렸다. 그 전에는 Python · TypeScript에만 있었다. 지금 문서는 tree-sitter 검색 기반만 적는다. 내린 까닭은 공개 문서에서 찾지 못했다. (github/docs 커밋 `eac1b74c`)

#### 3.5 그 밖

- `ra_ap_ide` 0.0.370(2026-12-07, 매주 자동 배포). rust-analyzer를 라이브러리로 쓰는 길이다. Rust 전용이고, 0.0.x라 API가 안정되지 않았고, 분석기를 통째로 싣는다. [rust-analyzer book — installation](https://github.com/rust-lang/rust-analyzer/blob/master/docs/book/src/installation.md)
- zoekt는 trigram 코드 검색이고 탐색 도구는 아니다. 순위에 심볼 정보를 쓰려고 Universal Ctags를 권한다. [sourcegraph/zoekt](https://github.com/sourcegraph/zoekt)
- ast-grep(`ast-grep-core` 0.51.4, 2026-12-12)은 tree-sitter 위의 구조 검색 · 린트 · 고쳐 쓰기다. 심볼 색인은 아니다.

#### 3.6 비교

| 방법 | Rust 데몬에 붙이는 비용 | 파일이 바뀔 때 | 정밀도 | 언어 |
|---|---|---|---|---|
| tree-sitter + tags/outline 쿼리 | 프로세스 안 MIT 크레이트 + 문법마다 크레이트 하나(C 컴파일) | 증분 재파싱, 바뀐 파일만 다시 태그 | 개요는 정확하다. 정의 · 참조는 이름 맞추기다. 같은 파일은 `locals.scm`이 있는 언어만 걸러지고, 파일을 건너면 모호하고, 패키지를 건너지 못한다 | `tags.scm`이 있는 문법(주요 언어 대부분). 참조 쪽 덮음은 얇다 |
| Universal Ctags | GPL 바이너리를 띄우고 JSON 줄을 읽는다 | 파일마다 다시 돌린다 | 정의만. 참조는 드물다 | 파서 약 160개 |
| SCIP | 언어마다 따로 도구 사슬(Node · JVM · Go · clang · rust-analyzer). `scip` 크레이트로 읽는다 | 프로젝트 · 리비전 단위 일괄 | 컴파일러 수준. 파일 · 패키지를 건넌다 | 인덱서 약 10개 |
| stack-graphs | archived. 들이지 않는 편이 낫다 | 증분 설계 | 범위를 아는 이름 풀이 | Java · JS · Python · TS(멈춤) |
| `ra_ap_ide` | 무겁고 API가 불안정하다 | 확인 못 함 | 정밀 | Rust만 |

### 4. 큰 저장소에서 파일 트리 · 전문 검색 · 파일 감시

아래 소스 링크의 커밋: ripgrep `3e85c6c1`, notify `ef32cf1b`, VS Code `5a0880be`(main, 2026-12-13).

#### 4.1 파일 트리: gitignore를 따르는 걷기

- **`ignore` 크레이트 0.4.35** (2026-11-22, ripgrep의 걷기).
  - 기본으로 `.ignore` · `.gitignore` · `.git/info/exclude` · 전역 gitignore(`core.excludesFile`, 없으면 `$XDG_CONFIG_HOME/git/ignore` → `~/.config/git/ignore`) · 부모 폴더의 ignore 파일을 읽는다. 숨은 파일은 건너뛰고, 심링크는 따라가지 않는다. git 규칙은 git 저장소 안에서만 쓴다(`require_git`). [`crates/ignore/src/walk.rs`](https://github.com/BurntSushi/ripgrep/blob/3e85c6c148fdce38a99ceeb9d2780dc7b03b4a4f/crates/ignore/src/walk.rs)
  - `build_parallel()`이 `WalkParallel`을 준다. `threads(0)`(기본)이면 스레드 수를 스스로 정한다. 병렬 걷기에서는 이름순 정렬을 쓰지 않는다.
  - **0.4.30(2026-07-17)부터 `IncrementalIgnore`가 있다** (`WalkBuilder::build_matchers()`). 경로 하나를 계층 ignore 파일에 견주고, 폴더마다 컴파일한 matcher를 캐시한다. 문서는 "when only a few changes are detected" 전체를 다시 걷지 않으려는 것이라고 한다. 감시가 준 경로를 거르는 데 맞는 모양이다. 주의할 점도 문서에 있다. 폴더마다 찍어 둔 사진이라 ignore 파일이 바뀌면 다시 지어야 하고, `filter_entry`는 돌리지 않고, 전체 걷기에 쓰면 안 된다. [`crates/ignore/src/incremental.rs`](https://github.com/BurntSushi/ripgrep/blob/3e85c6c148fdce38a99ceeb9d2780dc7b03b4a4f/crates/ignore/src/incremental.rs), [docs.rs 0.4.30](https://docs.rs/ignore/0.4.30/ignore/struct.IncrementalIgnore.html)
- **`git ls-files`와 다른 점.** v1은 `git ls-files -z`를 불렀다. 인자가 없으면 `--cached`("all tracked files")이고, `--others --exclude-standard`가 걸리지 않은 미추적 파일을 더한다. [git-ls-files](https://git-scm.com/docs/git-ls-files) gitignore 문서는 "Files already tracked by Git are not affected"라고 한다. [gitignore](https://git-scm.com/docs/gitignore) 그래서 ignore 규칙에 맞지만 추적 중인 파일을 `ls-files`는 내고, `ignore` 크레이트는 (문서의 규칙 목록으로 보아) 건너뛸 것이다. 크레이트 문서가 이것을 따로 말하지는 않는다.
- **gix(gitoxide) 0.91.0** (2026-11-22). `Repository::dirwalk` · `dirwalk_iter`(`dirwalk` 기능, 인덱스를 받아 추적 여부를 안다)와 `status()`(`status` 기능, "most similar to `git status --ignored=no`")가 있다. git 프로세스를 띄우지 않고 같은 판정을 할 길이다. 성능 수치는 찾지 못했다. [docs.rs gix 0.91.0](https://docs.rs/gix/0.91.0/gix/struct.Repository.html)
- **VS Code 탐색기.** `WorkbenchCompressibleAsyncDataTree`를 쓰고, 그 밑의 `ListView`는 보이는 범위의 행만 DOM에 넣는다. 폴더 자식은 펼칠 때 `fileService.resolve`로 읽는다. 수정 시각은 그것으로 정렬할 때만 읽는데, "can be expensive"라서다. `files.exclude` 기본은 `**/.git` · `**/.svn` · `**/.hg` · `**/.jj` · `**/.DS_Store` · `**/Thumbs.db`이고, `explorer.excludeGitIgnore` 기본은 `false`다. [`explorerView.ts`](https://github.com/microsoft/vscode/blob/5a0880be80b0c885ec4905e00fb105cb5d88cc5b/src/vs/workbench/contrib/files/browser/views/explorerView.ts), [`explorerModel.ts`](https://github.com/microsoft/vscode/blob/5a0880be80b0c885ec4905e00fb105cb5d88cc5b/src/vs/workbench/contrib/files/common/explorerModel.ts), [`files.contribution.ts`](https://github.com/microsoft/vscode/blob/5a0880be80b0c885ec4905e00fb105cb5d88cc5b/src/vs/workbench/contrib/files/browser/files.contribution.ts)
- **웹뷰 쪽 트리.** 큰 폴더에는 가상화된 행이 필요하다. v1의 WebKit 실측(가상화 없이 2천 행 0.3초, 2만 행 11초)이 그 근거다.
  - `@tanstack/react-virtual` 3.14.34(2026-12-10): 마크업 없는 가상화 도구다. `count` · `estimateSize` · `overscan`(기본 1) · `measureElement`를 받는다. [docs](https://tanstack.com/virtual/latest/docs/api/virtualizer)
  - `@headless-tree/react` 1.8.1(2026-11-24): 트리를 평평한 노드 목록으로 줘 아무 가상화 도구에나 얹게 한다. "100k+ items"를 내세우지만 수치는 없다. [lukasbach/headless-tree](https://github.com/lukasbach/headless-tree)
  - `react-arborist` 5.3.0(2026-12-07): `react-window`로 가상화가 들어 있다. [brimdata/react-arborist](https://github.com/brimdata/react-arborist)

#### 4.2 전문 검색

- **ripgrep 16.0.0** (2026-11-22). 라이브러리 크레이트는 같은 날 배포된 `grep` 0.4.2 · `grep-searcher` 0.1.18 · `grep-regex` 0.1.15 · `grep-matcher` 0.1.10 · `grep-printer` 0.3.2다. [releases](https://github.com/BurntSushi/ripgrep/releases)
  - `grep` 크레이트는 "ripgrep, as a library"라고 하면서도 "there is no high level documentation available yet… examples are sparse"라고 한다. [`crates/grep/src/lib.rs`](https://github.com/BurntSushi/ripgrep/blob/3e85c6c148fdce38a99ceeb9d2780dc7b03b4a4f/crates/grep/src/lib.rs)
  - `grep_searcher::MmapChoice` 기본은 `never`다. `auto()`는 `unsafe`인데, 파일이 도중에 바뀌면 `SIGBUS`가 날 수 있어서다. rg CLI는 파일 10개 이하를 찾을 때만 mmap을 쓴다. README는 mmap이 "better for single files"이고 버퍼 읽기가 "better for large directories"라고 한다. [`crates/searcher/src/searcher/mmap.rs`](https://github.com/BurntSushi/ripgrep/blob/3e85c6c148fdce38a99ceeb9d2780dc7b03b4a4f/crates/searcher/src/searcher/mmap.rs)
  - `grep_printer::JSON`은 `begin` · `end` · `match` · `context` JSON Lines를 낸다. UTF-8이 아닌 데이터는 `bytes` 아래 base64다. [`crates/printer/src/json.rs`](https://github.com/BurntSushi/ripgrep/blob/3e85c6c148fdce38a99ceeb9d2780dc7b03b4a4f/crates/printer/src/json.rs)
  - README가 드는 빠른 까닭은 유한 오토마타 · SIMD · 적극적인 리터럴 최적화, gitignore glob의 `RegexSet` 맞추기, `crossbeam` · `ignore`의 "lock-free parallel recursive directory iterator"다.
  - README 벤치마크(i9-12900K 5.2GHz, 날짜 없음): 리눅스 커널 트리에서 `rg -n -w '[A-Z]+_SUSPEND'` 0.082초, git grep 0.273초. 약 13GB 파일 하나(페이지 캐시)에서 `rg -w 'Sherlock [A-Z]\w+'` 1.042초. [README](https://github.com/BurntSushi/ripgrep/blob/3e85c6c148fdce38a99ceeb9d2780dc7b03b4a4f/README.md)
- **VS Code는 ripgrep 바이너리를 띄운다.** 지금 의존은 `@vscode/ripgrep-universal` ^1.18.0이고, darwin 바이너리는 ripgrep v15.0.1에 묶여 있다. 텍스트 검색은 `--hidden --no-require-git … --no-config --json`으로 띄우고, 파일 목록(빠른 열기)은 `rg --files --hidden --case-sensitive --no-require-git … --no-config`다. [`ripgrepTextSearchEngine.ts`](https://github.com/microsoft/vscode/blob/5a0880be80b0c885ec4905e00fb105cb5d88cc5b/src/vs/workbench/services/search/node/ripgrepTextSearchEngine.ts), [`ripgrepFileSearch.ts`](https://github.com/microsoft/vscode/blob/5a0880be80b0c885ec4905e00fb105cb5d88cc5b/src/vs/workbench/services/search/node/ripgrepFileSearch.ts), [binaries.lock.json](https://github.com/microsoft/vscode-ripgrep/blob/c7f5615e9925bd365986dd1fc36a0000f00b9071/binaries.lock.json)
- **빠른 열기(퍼지 찾기) 크레이트.**

  | 크레이트 | 판 · 날짜 | 출처가 말하는 것 |
  |---|---|---|
  | `nucleo` | 0.5.0, 2024-04-02 (저장소 마지막 커밋 2026-06-22) | 맞추기를 "on a background threadpool"에서 돌리고 UI 스레드를 시간 제한 넘게 막지 않는다. 입력을 잠금 없이 흘려 넣을 수 있다. fzf 점수를 쓰고 skim보다 "often around six times faster"라고 한다 [docs.rs](https://docs.rs/nucleo/0.5.0/nucleo/), [README](https://github.com/helix-editor/nucleo) |
  | `frizbee` | 0.13.0, 2026-08-13 | "SIMD typo-resistant fuzzy string matcher". 제 벤치마크(Chromium 경로 140만 개)에서 단일 스레드 22.36ms, nucleo 90.53ms [BENCHMARKS.md](https://github.com/saghen/frizbee/blob/a9d87a9e8d1516202c9115381e82fb6a21c9c34e/BENCHMARKS.md) |
  | `fuzzy-matcher` | 0.3.7, 2020-10-04 | skim 알고리즘. 손을 놓은 편이다 |

#### 4.3 파일 감시

- **`notify` 9.0.0** (2026-11-21, Rust 1.91 이상). 디바운서 `notify-debouncer-mini` · `notify-debouncer-full`은 둘 다 0.8.0(2026-11-21)이다. v1이 쓰던 mini 0.7과는 0.8에서 깨지는 변경이 있다. [crates.io notify](https://crates.io/crates/notify)
  - macOS 기본 백엔드는 FSEvents다. 9.0.0에서 `fsevent-sys` 대신 `objc2-core-services`를 쓴다. `macos_kqueue` 기능을 켜면 kqueue로 바뀐다. [`notify/Cargo.toml`](https://github.com/notify-rs/notify/blob/ef32cf1b750781bf0c1a83db7990c26209b40d45/notify/Cargo.toml)
  - FSEvents의 한계(notify 문서의 "Known Problems"와 `fsevent.rs`):
    - 이름 바꾸기는 옛 경로와 새 경로를 짝짓지 못해 `RenameMode::Any`로 온다.
    - 합쳐지거나 버려진 이벤트는 `Flag::Rescan`으로 온다. 애플 가이드도 `MustScanSubDirs`면 "you must recursively rescan the path"이고, 커널 · 사용자 쪽에서 버려지면 "you must do a full scan"이라고 한다. [Apple FSEvents Programming Guide](https://developer.apple.com/library/archive/documentation/Darwin/Conceptual/FSEvents_ProgGuide/UsingtheFSEventsFramework/UsingtheFSEventsFramework.html)
    - 감시 뿌리 수에 상한(`floor(soft RLIMIT_NOFILE/12)`, 256이면 21)을 둔다. 문서는 애플이 정한 상한이 아니라 조심하려는 값이라고 한다.
    - `watch()`를 N번 따로 부르면 O(N²)이라 `update_paths`로 묶으라고 한다.
    - 남의 소유 파일은 잘 못 본다.
    - [`notify/src/lib.rs`](https://github.com/notify-rs/notify/blob/ef32cf1b750781bf0c1a83db7990c26209b40d45/notify/src/lib.rs), [`notify/src/fsevent.rs`](https://github.com/notify-rs/notify/blob/ef32cf1b750781bf0c1a83db7990c26209b40d45/notify/src/fsevent.rs)
  - kqueue는 감시하는 파일 · 폴더마다 fd를 하나 쥐어, 큰 재귀 감시는 `MaxFilesWatch`로 실패할 수 있다. 문서는 "On macOS, use FSEvents for large trees"라고 한다.
- **디바운서.** mini는 "one event per timeframe per file"을 낸다. 0.8부터 놓쳤을 수 있으면 `Rescan`을 바로 보낸다. full은 이름 바꾸기 From/To 짝짓기와 연쇄 합치기, 대기 이벤트의 경로 고치기, 중복 생성 버리기를 더하고, macOS · Windows에서는 파일 ID 캐시(`FileIdMap`)로 이름 바꾸기를 잇는다. 그 캐시는 감시 경로를 `WalkDir`로 처음부터 걷는데, gitignore를 모르므로 큰 트리에서 메모리와 시간이 든다. [`notify-debouncer-full/src/lib.rs`](https://github.com/notify-rs/notify/blob/ef32cf1b750781bf0c1a83db7990c26209b40d45/notify-debouncer-full/src/lib.rs), [`notify-debouncer-full/src/cache.rs`](https://github.com/notify-rs/notify/blob/ef32cf1b750781bf0c1a83db7990c26209b40d45/notify-debouncer-full/src/cache.rs)
- **VS Code의 감시.**
  - 재귀 감시는 `@parcel/watcher`(^2.5.6)로 하고, 비재귀는 Node `fs.watch`다. 감시는 따로 떨어진 `UtilityProcess`에서 돈다. [File Watcher Internals](https://github.com/microsoft/vscode/wiki/File-Watcher-Internals)
  - macOS 백엔드는 `fs-events`다. Parcel의 50ms 뒤에 75ms를 더 기다려 모으고, 한 번에 500개씩 200ms 쉬며 내보내고, 최대 3만 개까지 버퍼한다. darwin에서는 `~/Library/Containers`를 늘 뺀다. 거기를 보면 macOS 14가 접근 확인 창을 띄워서다. [`parcelWatcher.ts`](https://github.com/microsoft/vscode/blob/5a0880be80b0c885ec4905e00fb105cb5d88cc5b/src/vs/platform/files/node/watcher/parcel/parcelWatcher.ts)
  - `files.watcherExclude` 기본은 `.git/objects/**` · `.git/subtree-cache/**` · `.hg/store/**`다.
  - `@parcel/watcher` README는 큰 변경(예: `git checkout`) 동안 이벤트를 "throttled and coalesced"하고 파일마다 알림 하나만 준다고 한다. [parcel-bundler/watcher](https://github.com/parcel-bundler/watcher)
- **나중의 Windows · Linux.**
  - inotify는 재귀가 아니다. 하위 폴더마다 감시를 걸어야 하고, 큰 트리에서는 "can take a significant amount time"이 걸린다. 새 하위 폴더는 경쟁 상태가 생긴다. `max_user_watches`는 실제 사용자 ID마다의 상한이다. 큐가 넘치면 `IN_Q_OVERFLOW`가 온다. [inotify(7)](https://man7.org/linux/man-pages/man7/inotify.7.html)
  - ReadDirectoryChangesW는 버퍼가 넘치면 "the entire contents of the buffer are discarded"다. 네트워크 공유에서는 64KB보다 큰 버퍼가 실패한다. notify 9는 감시마다 64KiB 버퍼를 쓰고, 버려지면 rescan 이벤트를 낸다. [ReadDirectoryChangesW](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-readdirectorychangesw)
  - `watchexec` 라이브러리 8.5.0은 `notify` 9.0.0 위에 있고, ignore 판정은 `ignore` + `gix-config`로 한다. [watchexec Cargo.toml](https://github.com/watchexec/watchexec/blob/001204672d98ca34b3e72b1a9b0e5dcc5b97e7eb/crates/lib/Cargo.toml)

출처가 수치를 내지 않은 것: notify, gix의 dirwalk · status, `@parcel/watcher`, TanStack Virtual은 벤치마크가 없다.

## v1 탐색기에서 다시 쓸 만한 것

`v1-final`에서 `git ls-tree -r v1-final src/features/code src/features/files`로 본 것이다. 화면 쪽은 시험을 포함해 1,246줄이다(code 562줄 · files 684줄). 그 밑의 Rust는 시험을 포함해 2,540줄이다: `crates/atelier-core/src/worktree.rs` 727줄, `worktree_file.rs` 463줄, `worktree_watch.rs` 748줄, `src-tauri/src/watcher.rs` 602줄.

| 무엇 | v1에서 하는 일 | v2에서 |
|---|---|---|
| **파일 읽기의 답 갈래** (`worktree_file.rs`의 `WorktreeFile`, 화면 `code/types.ts`) | `Text` · `Image` · `Binary`(앞 8KB에 NUL, git과 같은 판정) · `NotUtf8` · `TooLarge`(5MB, 읽기 전에 크기로 가름) · `Missing` · `WorktreeMissing` · `OutsideLink` · `Unreadable`. 경로 가드가 두 겹이다: 글자로 `..` · 절대 경로를 막고, 실제 경로를 풀어 워크트리 안인지 본다 | 데몬의 "파일 읽기" 답으로 거의 그대로 옮길 만하다. 다만 열쇠가 v1의 (work slug, 프로젝트 slug)라 v2 어휘로 다시 묶어야 한다 |
| **트리 목록 규칙** (`worktree.rs`) | `git ls-files -z`를 두 번 부른다(걸리지 않은 것 / 처음 걸리는 맨 위 자리). 걸린 폴더는 자식을 읽지 않고, 펼칠 때 디스크를 한 겹 읽는다. 한 겹이 2천 개를 넘으면 앞 2천 개만 싣고 나머지는 수(`omitted`)로 말한다. 폴더 먼저, 대소문자 무시 이름순. 심링크는 따라가지 않고, 하위 모듈은 펼치지 않는다. 진짜 git 워크트리로 시험한다 | 규칙과 시험은 다시 쓸 만하다. 걷는 엔진은 그대로 git을 띄울 수도, `ignore`나 gix로 바꿀 수도 있다(4.1). 바꾸면 "추적 중인데 ignore에 맞는 파일"의 처리가 달라진다 |
| **감시 경로 판정** (`worktree_watch.rs`) | 디바운스 한 번의 경로 묶음을 받아 걸리지 않은 변경이 있던 워크트리를 낸다. 마지막 트리가 알려 준 "걸린 맨 위 폴더" 아래는 묻지 않고 버린다(빌드 폭주 대부분이 여기서 끝난다). 남은 것은 `git check-ignore`에 깊이별로 폴더 이름만 물어 비용을 묶는다. FSEvents가 주는 `/private/var/…` 꼴도 맞춘다 | 생각과 시험은 다시 쓸 만하다. 프로세스 밖 `git check-ignore` 대신 `ignore`의 `IncrementalIgnore`(0.4.30+)를 쓸 수 있는지는 시험해 봐야 안다(4.1) |
| **워처 배선** (`src-tauri/src/watcher.rs`) | `notify-debouncer-mini` 0.7, 300ms 디바운스, 감시 계획 셋 | 데몬으로 옮긴다. notify 9 · mini 0.8은 깨지는 변경(`Rescan` 묶음)이 있다(4.3) |
| **강조된 코드 보기** (`HighlightedCode.tsx` · `code-theme.ts`) | `@pierre/diffs` 1.5.2의 `File`을 `Virtualizer` 안에 둔다. 워커 2개, 엔진 `shiki-wasm`, 워커 기동 한도 60초. 풀이 서기 전에는 앱의 평문 보기(`PlainCode`)가 같은 자리에 글자를 세운다. 워커를 잃으면 강조 상한을 2만 줄에서 2천 줄로 내린다. 색은 shiki `css-variables` 테마로 앱 전역 `--syntax-*` 토큰을 읽는다 | @pierre/diffs를 코드 보기로 남기면 1.7.3로 올려 거의 그대로 쓴다. Monaco나 CodeMirror로 가면 "먼저 평문, 뒤에 색"과 토큰 ↔ 강조 범위 표 같은 생각만 남는다 |
| **안내 카드** (`CodeView.tsx` · `Notice.tsx` · `file-size.ts`) | 답 갈래 하나에 몸 하나를 주는 `switch`. 마지막을 `never`로 둬 코어가 갈래를 더하면 컴파일에서 깨진다 | 편집기와 상관없이 다시 쓸 만하다 |
| **파일 트리 화면** (`FilesTree.tsx` · `folds.ts`) | spec 트리의 `TreeRows` 위에 선다(가상화 없음). 접힘을 (work, 프로젝트)별로 세션 동안 기억한다. 지금 파일이 바뀌면 조상을 펴고 트리 상자만 민다(`scrollIntoView`를 쓰지 않는 까닭이 주석에 있다). 걸린 폴더는 펼칠 때 한 겹 읽는다. 이 Work가 바꾼 파일을 파랗게 한다 | 동작 규칙은 다시 쓸 만하다. 행 그리기는 가상화로 바꿔야 큰 저장소를 받는다(v1 실측 2만 행 11초) |
| **쿼리 키와 무효화** (`files/hooks.ts` · `follow-worktrees.ts`) | 보일 때만 읽는다. 감시 · 창 포커스 · 턴 끝 신호가 한 문(`invalidateMerging`)을 지난다. 도는 조회는 버리지 않고, 그동안 온 신호는 끝난 뒤 한 번 더 읽는다(IPC는 끊을 수 없어 git이 겹겹이 돌던 문제) | 신호의 출처만 Tauri 이벤트에서 데몬 구독으로 바꾸면 그대로 맞는다 |

v1이 남긴 WKWebView 사실(1.4)과 시험 하부의 사실도 쓸모가 있다. 예를 들어 macOS 27의 Playwright WebKit이 페이지 스레드를 흘려, L3 워커가 32페이지마다 브라우저를 새로 띄운다(#439 「시험」).

## v2 결정(코드 탐색기 첫 판 범위, 데몬이 맡을 것)에 주는 함의

여기는 선택지와 그 근거만 적는다. 고르는 것은 grilling 티켓의 몫이다.

### 코드 보기 컴포넌트의 선택지

| 선택지 | 얻는 것 | 치르는 것 |
|---|---|---|
| **A. stock Monaco, 기능 골라 담기** | peek 정의 · 참조, sticky scroll, 미니맵, 개요 빠른 열기, 의미 토큰이 들어 있다. 답은 `register*Provider`로 꽂으면 되고, 출처가 LSP든 tree-sitter든 상관없다 | 처음 받는 JS 3.3MB(856KB gz)와 워커 332KB. WKWebView에서는 textarea 입력 길이고 그 길의 버그가 열려 있다(읽기 전용이면 덜 걸린다). 다른 파일 peek은 앱이 그 파일의 모델을 먼저 세워야 한다. 내장 LSP 클라이언트는 alpha이고, 붙이면 고른 효과가 사라진다(4.0MB) |
| **B. monaco-vscode-api + monaco-languageclient** | VS Code 서비스와 언어 클라이언트를 가장 가깝게 옮긴다 | CodinGame 판(41.x)에 묶이고, 가장 무겁다(`@codingame/monaco-vscode-api` 압축 풀린 패키지만 63.8MB. 번들은 재지 않았다) |
| **C. CodeMirror 6** | 가볍다(TS · Rust 포함 496KB, 168KB gz). 공식 LSP 클라이언트가 있고 전송이 단순하다 | 미니맵 · sticky scroll · 개요 · peek을 직접 짓는다. LSP 클라이언트에 documentSymbol · workspace/symbol이 없어 `request()`로 보탠다 |
| **D. @pierre/diffs를 보기로 남기고 탐색을 얹기** | v1 자산과 WKWebView 검증(G1 · 사실 12)을 그대로 쓴다. diff 보기와 같은 라이브러리다. 처음 받는 JS가 가장 작다(261KB, 73KB gz) | 접기 · 미니맵 · peek · hover 창을 모두 앱이 짓는다. `onTokenClick` · `onTokenEnter`가 받침이다 |

섞는 길도 있다. 예를 들어 diff는 @pierre/diffs로 두고 코드 보기만 A나 C로 간다.

### 탐색 지능의 출처

- **LSP만.** 가장 정확하다. 그러나 언어마다 서버를 깔아야 하고(TS는 6과 7로 갈린다), 서버 수명 · 메모리를 데몬이 돌봐야 한다. 메모리 수치는 공식 출처에 없다.
- **tree-sitter만.** 데몬 안에서 돌고, 증분이고, 서버 설치가 필요 없다. 개요(문서 심볼)는 정확하다. 정의 · 참조는 이름 맞추기라 같은 이름이 여럿이면 갈린다. 언어마다 `tags.scm`의 덮음이 다르다. GitHub와 Helix가 이 층을 쓴다.
- **겹으로.** tree-sitter로 개요와 대략의 정의를 곧바로 주고, 서버가 있으면 LSP 답으로 바꿔 준다. 출처는 섞여도 편집기 쪽 꽂는 자리(A의 provider, C의 명령 · 패널)는 같다.
- **SCIP.** 정밀하지만 리비전 단위 일괄 색인이다. 증분 모드를 내세우는 인덱서를 찾지 못했다. 에이전트가 파일을 고치는 동안 따라와야 하는 탐색기에는 그대로는 맞지 않는다(추론). Universal Ctags는 정의만 주고 GPL이다. stack-graphs는 archived다.

### LSP를 쓴다면 중계의 모양

- **(a) 날 중계.** 데몬은 서버를 띄우고 틀만 벗긴다. 웹뷰의 LSP 클라이언트가 동기화 · 요청 ID를 쥔다. Tauri 쪽 길은 이벤트가 아니라 채널이다. 서버 하나는 클라이언트 하나만 받는다.
- **(b) localhost WebSocket.** 웹뷰가 곧장 붙는다. CSP `connect-src`와 Origin 검사가 필요하다. WKWebView에서 `tauri://localhost`가 `ws://127.0.0.1`을 열 수 있는지는 확인하지 못했다.
- **(c) 데몬이 LSP 클라이언트.** 데몬이 동기화 · ID · 취소를 쥐고, 클라이언트에는 "정의 · 참조 · 개요 · hover" 같은 타입 붙은 요청을 낸다. Lapce의 `lapce-proxy`와 Zed의 원격 모드가 이 모양이다. 데스크톱 클라이언트가 여럿이거나, 같은 질의를 다른 표면(예: MCP 도구)에도 내주려 할 때 gopls 데몬 모드처럼 서버 쪽에 공유 기능이 없는 한 이 모양만 서버를 나눌 수 있다(스펙의 "one server serves one tool"에서 나오는 추론). 대신 편집기 쪽 LSP 클라이언트 라이브러리는 쓰지 않고 provider로 꽂는다.

### 데몬이 맡을 수 있는 것 (부품 후보)

| 일 | 후보 | 걸리는 사실 |
|---|---|---|
| 파일 트리 | `git ls-files`(v1) · `ignore` 0.4.35 · gix 0.91 | 추적 중인데 ignore에 맞는 파일의 처리가 다르다. 펼칠 때 읽기와 한 겹 상한은 v1 규칙 |
| 파일 읽기 | v1 `WorktreeFile` 갈래 | 5MB · NUL · UTF-8 판정 |
| 감시 | `notify` 9.0.0(FSEvents) + 디바운서 0.8 + ignore 판정(`IncrementalIgnore` 또는 `git check-ignore`) | 이름 바꾸기 짝 없음, `Rescan`이면 다시 걷기, mini 0.7 → 0.8 깨짐. full의 파일 ID 캐시는 gitignore를 모르고 전체를 걷는다 |
| 전문 검색 | `grep-*` 크레이트를 프로세스 안에서 · `rg` 바이너리를 띄우기(VS Code 방식, `--json`) | 크레이트 문서가 빈약하다. 바이너리는 배포물에 실어야 한다 |
| 빠른 열기 | `nucleo` 0.5.0 · `frizbee` 0.13.0 | nucleo는 2024-04 이후 배포가 없다 |
| 심볼 · 개요 | `tree-sitter` 0.27.2 + 문법 크레이트 + `tags.scm`/개요 쿼리 | 언어마다 문법 크레이트(C 컴파일)와 쿼리 손질 |
| LSP 수명 | stdio 자식 프로세스, `--clientProcessId`, 죽으면 다시 띄우기. 타입은 `gen-lsp-types` 0.11 | 클라이언트 쪽 Rust 크레이트가 마땅치 않다(`async-lsp`는 옛 `lsp-types`에 묶임) |

### OS seam에 닿는 곳

- 감시는 OS마다 다르게 깨진다. macOS FSEvents는 합치고 버리면 `MustScanSubDirs`, Linux inotify는 재귀가 아니고 감시 수 상한이 있다, Windows ReadDirectoryChangesW는 버퍼가 넘치면 통째로 버린다. notify가 감싸 주지만 "다시 걸어라"를 받는 쪽은 데몬이다(4.3).
- WebKit 판은 macOS 판에 묶여 앱 업데이트로 고칠 수 없다(1.4). Tauri는 Windows에서 스스로 업데이트하는 WebView2(Chromium)를, Linux에서 webkit2gtk를 쓴다. 그래서 편집기의 브라우저별 버그 목록이 OS마다 갈린다. 예를 들어 Monaco의 EditContext 길은 Windows에서만 탄다. [Tauri — Webview Versions](https://v2.tauri.app/reference/webview-versions/)

### 첫 판 범위를 가를 사실

- 큰 폴더를 다루려면 트리 행은 가상화가 필요하다(v1 실측). VS Code 탐색기도 보이는 행만 DOM에 넣고, 자식은 펼칠 때 읽는다.
- "VS Code 수준"의 많은 부분(peek · sticky scroll · 미니맵)은 편집기 컴포넌트가 주고, 나머지(트리 · 저장소 검색 · 빠른 열기 · 심볼 색인)는 데몬과 앱이 짓는다. 어느 편집기를 골라도 뒤쪽은 남는다.
- tree-sitter 개요 + 파일 안 찾기 + 저장소 전문 검색 + 빠른 열기는 언어 서버 없이 된다. 정확한 정의 · 참조는 LSP가 있어야 한다.

## 출처 목록

판 · 날짜는 [npm 레지스트리](https://registry.npmjs.org/), [crates.io API](https://crates.io/api/v1/crates/), GitHub API(`gh api repos/<owner>/<repo>`, 릴리스 · archived · pushed_at)에서 2026-12-13에 읽었다.

**편집기 · 뷰어**
- Monaco: [README (v0.58.0)](https://github.com/microsoft/monaco-editor/blob/v0.58.0/README.md), [CHANGELOG (v0.58.0)](https://github.com/microsoft/monaco-editor/blob/v0.58.0/CHANGELOG.md), [docs/integrate-esm.md](https://github.com/microsoft/monaco-editor/blob/main/docs/integrate-esm.md), [monaco-lsp-client README](https://github.com/microsoft/monaco-editor/blob/main/monaco-lsp-client/README.md), [monaco-lsp-client 기능 어댑터](https://github.com/microsoft/monaco-editor/tree/main/monaco-lsp-client/src/adapters/languageFeatures). 패키지 `monaco-editor@0.58.0`의 `monaco.d.ts`, `esm/vs/features/`, `esm/external/monaco-lsp-client/out/index.d.ts`, `esm/vs/editor/common/services/inMemoryTextModelService.js`, `esm/vs/editor/standalone/browser/standaloneServices.js`
- Monaco 이슈: [#5390](https://github.com/microsoft/monaco-editor/issues/5390), [#4796](https://github.com/microsoft/monaco-editor/issues/4796), [#5563](https://github.com/microsoft/monaco-editor/issues/5563), [#2205](https://github.com/microsoft/monaco-editor/issues/2205)
- monaco-vscode-api: [CodinGame/monaco-vscode-api](https://github.com/CodinGame/monaco-vscode-api). monaco-languageclient: [TypeFox/monaco-languageclient](https://github.com/TypeFox/monaco-languageclient), [레지스트리 11.1.0](https://registry.npmjs.org/monaco-languageclient/11.1.0)
- CodeMirror: [codemirror.net](https://codemirror.net/), [System Guide](https://codemirror.net/docs/guide/), [million-line 예제](https://codemirror.net/examples/million/), [lsp-client 문서](https://codemirror.net/docs/ref/#lsp-client), [codemirror/dev (archived)](https://github.com/codemirror/dev), [새 이슈 트래커](https://code.haverbeke.berlin/codemirror/dev/issues) — [#1809](https://code.haverbeke.berlin/codemirror/dev/issues/1809), [#1403](https://code.haverbeke.berlin/codemirror/dev/issues/1403), [GitHub #1673](https://github.com/codemirror/dev/issues/1673). 패키지 `@codemirror/state` · `view` · `language` · `lsp-client@6.3.2`의 `dist/index.d.ts`, `@codemirror/lsp-client`의 `README.md` · `CHANGELOG.md`
- @pierre/diffs: [npm](https://www.npmjs.com/package/@pierre/diffs). 패키지 `@pierre/diffs@1.7.3`의 `README.md`, `dist/managers/InteractionManager.d.ts`, `dist/types.d.ts`, `dist/search/index.d.ts`, `dist/edit/index.d.ts`
- 그 밖: [@shikijs/monaco](https://www.npmjs.com/package/@shikijs/monaco), [@replit/codemirror-minimap](https://www.npmjs.com/package/@replit/codemirror-minimap), [ace-builds](https://www.npmjs.com/package/ace-builds)
- WebKit: [Tauri — Webview Versions](https://v2.tauri.app/reference/webview-versions/), [MDN EditContext](https://developer.mozilla.org/en-US/docs/Web/API/EditContext), [browser-compat-data `api/EditContext.json`](https://github.com/mdn/browser-compat-data/blob/main/api/EditContext.json)

**LSP와 중계**
- [LSP 3.18 specification](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.18/specification/), [`_data/specifications.yml`](https://github.com/microsoft/language-server-protocol/blob/gh-pages/_data/specifications.yml)
- Tauri: [Calling the Frontend from Rust](https://v2.tauri.app/develop/calling-frontend/), [`tauri::ipc::Channel` 2.13.1](https://docs.rs/tauri/2.13.1/tauri/ipc/struct.Channel.html), [CSP](https://v2.tauri.app/security/csp/), [Configuration](https://v2.tauri.app/reference/config/), [WebSocket plugin](https://v2.tauri.app/plugin/websocket/)
- [W3C CSP3](https://www.w3.org/TR/CSP3/), [RFC 6455 §10.2](https://www.rfc-editor.org/rfc/rfc6455#section-10.2)
- VS Code: [Language Server Extension Guide](https://code.visualstudio.com/api/language-extensions/language-server-extension-guide), [Extension Host](https://code.visualstudio.com/api/advanced-topics/extension-host)
- 편집기 소스: [Zed `crates/lsp/src/lsp.rs` @e67381a8](https://github.com/zed-industries/zed/blob/e67381a8/crates/lsp/src/lsp.rs), Zed `crates/project/src/lsp_store.rs` (같은 커밋), [Helix `helix-lsp/src/client.rs` @ffcec2e](https://github.com/helix-editor/helix/blob/ffcec2e/helix-lsp/src/client.rs), [Lapce `lapce-rpc/src/proxy.rs` @fbd06b3](https://github.com/lapce/lapce/blob/fbd06b3/lapce-rpc/src/proxy.rs)
- 크레이트: [lsp-types](https://crates.io/crates/lsp-types), [gen-lsp-types](https://crates.io/crates/gen-lsp-types), [lsp-server](https://crates.io/crates/lsp-server), [tower-lsp](https://crates.io/crates/tower-lsp), [tower-lsp-server](https://crates.io/crates/tower-lsp-server), [async-lsp](https://crates.io/crates/async-lsp), [lsp-ws-proxy](https://crates.io/crates/lsp-ws-proxy), [rust-analyzer `crates/rust-analyzer/Cargo.toml`](https://github.com/rust-lang/rust-analyzer/blob/master/crates/rust-analyzer/Cargo.toml)
- 서버: [rust-analyzer binary](https://rust-analyzer.github.io/book/rust_analyzer_binary.html), [typescript-language-server](https://github.com/typescript-language-server/typescript-language-server), [typescript-go `cmd/tsc` @9cb19ed](https://github.com/microsoft/typescript-go/tree/9cb19ed/cmd/tsc), [npm typescript](https://registry.npmjs.org/typescript), [basedpyright](https://docs.basedpyright.com/latest/installation/command-line-and-language-server/), [gopls](https://go.dev/gopls/), [gopls daemon](https://go.dev/gopls/daemon)

**LSP 없이**
- tree-sitter: [Code Navigation Systems](https://github.com/tree-sitter/tree-sitter/blob/v0.27.2/docs/src/4-code-navigation.md), [Advanced Parsing](https://github.com/tree-sitter/tree-sitter/blob/v0.27.2/docs/src/using-parsers/3-advanced-parsing.md), [Syntax Highlighting](https://github.com/tree-sitter/tree-sitter/blob/v0.27.2/docs/src/3-syntax-highlighting.md), [`crates/tags/src/tags.rs`](https://github.com/tree-sitter/tree-sitter/blob/v0.27.2/crates/tags/src/tags.rs), [tree-sitter-rust `queries/tags.scm`](https://github.com/tree-sitter/tree-sitter-rust/blob/master/queries/tags.scm), [tree-sitter-typescript](https://github.com/tree-sitter/tree-sitter-typescript)
- [GitHub Docs — Navigating code on GitHub](https://github.com/github/docs/blob/main/content/repositories/working-with-files/using-files/navigating-code-on-github.md), [Zed — languages](https://github.com/zed-industries/zed/blob/main/docs/src/extensions/languages.md), [Helix — tags](https://github.com/helix-editor/helix/blob/master/book/src/guides/tags.md), [Sourcegraph — search-based](https://sourcegraph.com/docs/code-navigation/search-based-code-navigation), [Sourcegraph — precise](https://sourcegraph.com/docs/code-navigation/precise-code-navigation)
- Universal Ctags: [releases](https://github.com/universal-ctags/ctags/releases), [`ctags-json-output.5.rst`](https://github.com/universal-ctags/ctags/blob/v6.2.1/docs/man/ctags-json-output.5.rst), [`ctags.1.rst`](https://github.com/universal-ctags/ctags/blob/v6.2.1/docs/man/ctags.1.rst), [GPL FAQ](https://www.gnu.org/licenses/gpl-faq.html#MereAggregation)
- SCIP: [scip-code/scip](https://github.com/scip-code/scip), [`docs/DESIGN.md`](https://github.com/scip-code/scip/blob/main/docs/DESIGN.md), [crates.io scip](https://crates.io/crates/scip)
- [github/stack-graphs](https://github.com/github/stack-graphs), [rust-analyzer book — installation](https://github.com/rust-lang/rust-analyzer/blob/master/docs/book/src/installation.md), [sourcegraph/zoekt](https://github.com/sourcegraph/zoekt)

**데몬 성능**
- ripgrep @3e85c6c1: [README](https://github.com/BurntSushi/ripgrep/blob/3e85c6c148fdce38a99ceeb9d2780dc7b03b4a4f/README.md), [`ignore/src/walk.rs`](https://github.com/BurntSushi/ripgrep/blob/3e85c6c148fdce38a99ceeb9d2780dc7b03b4a4f/crates/ignore/src/walk.rs), [`ignore/src/incremental.rs`](https://github.com/BurntSushi/ripgrep/blob/3e85c6c148fdce38a99ceeb9d2780dc7b03b4a4f/crates/ignore/src/incremental.rs), [`grep/src/lib.rs`](https://github.com/BurntSushi/ripgrep/blob/3e85c6c148fdce38a99ceeb9d2780dc7b03b4a4f/crates/grep/src/lib.rs), [`searcher/src/searcher/mmap.rs`](https://github.com/BurntSushi/ripgrep/blob/3e85c6c148fdce38a99ceeb9d2780dc7b03b4a4f/crates/searcher/src/searcher/mmap.rs), [`printer/src/json.rs`](https://github.com/BurntSushi/ripgrep/blob/3e85c6c148fdce38a99ceeb9d2780dc7b03b4a4f/crates/printer/src/json.rs), [releases](https://github.com/BurntSushi/ripgrep/releases), [docs.rs IncrementalIgnore](https://docs.rs/ignore/0.4.30/ignore/struct.IncrementalIgnore.html)
- git: [git-ls-files](https://git-scm.com/docs/git-ls-files), [gitignore](https://git-scm.com/docs/gitignore). gix: [docs.rs 0.91.0](https://docs.rs/gix/0.91.0/gix/struct.Repository.html)
- notify @ef32cf1b: [`notify/Cargo.toml`](https://github.com/notify-rs/notify/blob/ef32cf1b750781bf0c1a83db7990c26209b40d45/notify/Cargo.toml), [`notify/src/lib.rs`](https://github.com/notify-rs/notify/blob/ef32cf1b750781bf0c1a83db7990c26209b40d45/notify/src/lib.rs), [`notify/src/fsevent.rs`](https://github.com/notify-rs/notify/blob/ef32cf1b750781bf0c1a83db7990c26209b40d45/notify/src/fsevent.rs), [`notify-debouncer-full/src/lib.rs`](https://github.com/notify-rs/notify/blob/ef32cf1b750781bf0c1a83db7990c26209b40d45/notify-debouncer-full/src/lib.rs), [`notify-debouncer-full/src/cache.rs`](https://github.com/notify-rs/notify/blob/ef32cf1b750781bf0c1a83db7990c26209b40d45/notify-debouncer-full/src/cache.rs)
- [Apple FSEvents Programming Guide](https://developer.apple.com/library/archive/documentation/Darwin/Conceptual/FSEvents_ProgGuide/UsingtheFSEventsFramework/UsingtheFSEventsFramework.html), [inotify(7)](https://man7.org/linux/man-pages/man7/inotify.7.html), [ReadDirectoryChangesW](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-readdirectorychangesw)
- VS Code @5a0880be: [`ripgrepTextSearchEngine.ts`](https://github.com/microsoft/vscode/blob/5a0880be80b0c885ec4905e00fb105cb5d88cc5b/src/vs/workbench/services/search/node/ripgrepTextSearchEngine.ts), [`ripgrepFileSearch.ts`](https://github.com/microsoft/vscode/blob/5a0880be80b0c885ec4905e00fb105cb5d88cc5b/src/vs/workbench/services/search/node/ripgrepFileSearch.ts), [`parcelWatcher.ts`](https://github.com/microsoft/vscode/blob/5a0880be80b0c885ec4905e00fb105cb5d88cc5b/src/vs/platform/files/node/watcher/parcel/parcelWatcher.ts), [`explorerView.ts`](https://github.com/microsoft/vscode/blob/5a0880be80b0c885ec4905e00fb105cb5d88cc5b/src/vs/workbench/contrib/files/browser/views/explorerView.ts), [`explorerModel.ts`](https://github.com/microsoft/vscode/blob/5a0880be80b0c885ec4905e00fb105cb5d88cc5b/src/vs/workbench/contrib/files/common/explorerModel.ts), [`files.contribution.ts`](https://github.com/microsoft/vscode/blob/5a0880be80b0c885ec4905e00fb105cb5d88cc5b/src/vs/workbench/contrib/files/browser/files.contribution.ts), [File Watcher Internals](https://github.com/microsoft/vscode/wiki/File-Watcher-Internals), [vscode-ripgrep `binaries.lock.json`](https://github.com/microsoft/vscode-ripgrep/blob/c7f5615e9925bd365986dd1fc36a0000f00b9071/binaries.lock.json), [parcel-bundler/watcher](https://github.com/parcel-bundler/watcher)
- 퍼지 찾기: [nucleo docs](https://docs.rs/nucleo/0.5.0/nucleo/), [nucleo README](https://github.com/helix-editor/nucleo), [frizbee BENCHMARKS.md](https://github.com/saghen/frizbee/blob/a9d87a9e8d1516202c9115381e82fb6a21c9c34e/BENCHMARKS.md). watchexec: [`crates/lib/Cargo.toml`](https://github.com/watchexec/watchexec/blob/001204672d98ca34b3e72b1a9b0e5dcc5b97e7eb/crates/lib/Cargo.toml)
- 웹뷰 트리: [TanStack Virtual](https://tanstack.com/virtual/latest/docs/api/virtualizer), [headless-tree](https://github.com/lukasbach/headless-tree), [react-arborist](https://github.com/brimdata/react-arborist)

**v1 (`v1-final` 태그)**
- `src/features/code/*`, `src/features/files/*`, `src/features/works/SpecTree.tsx`, `crates/atelier-core/src/worktree.rs`, `worktree_file.rs`, `worktree_watch.rs`, `src-tauri/src/watcher.rs`, `vite.config.ts`
- v1 스펙 [#439 git 연동 판 01](https://github.com/Broco98/atelier/issues/439)(관문 G1 · G4 · G6, 결정 S26 · S31), [#481 files 08/11](https://github.com/Broco98/atelier/issues/481)

## 확인하지 못한 것

- WKWebView에서 `tauri://localhost` 출처가 `ws://127.0.0.1`을 열 수 있는가(시험하지 않음).
- Monaco 워커가 빌드된 Tauri 앱에서 뜨는가. v1의 @pierre/diffs 워커는 떴지만 Monaco로는 재지 않았다.
- Tauri 채널 처리량, rust-analyzer · tsserver · gopls 메모리의 공식 수치.
- monaco-vscode-api · monaco-languageclient의 번들 크기(재지 않았다).
- `ignore` 크레이트가 git 인덱스를 보지 않는다는 것(문서의 규칙 목록에서 한 추론).
- SCIP 인덱서 가운데 증분 · 감시 모드가 있는 것.
- GitHub가 stack-graphs 정밀 탐색을 내린 까닭.
- ripgrep README 벤치마크의 날짜, notify · gix · `@parcel/watcher` · TanStack Virtual의 성능 수치.
- Universal Ctags를 앱과 함께 싣는 것이 이 앱에 맞는지(법적 판단).
