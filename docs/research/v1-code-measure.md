# v1에서 들고 갈 Rust 코드 실측

[v1에서 들고 갈 코드 실측](https://github.com/Broco98/atelier/issues/669) ticket의 결과다. [저장소 배치](https://github.com/Broco98/atelier/issues/670)와 [OS seam](https://github.com/Broco98/atelier/issues/671) 결정에 쓸 사실만 적는다. 결정은 하지 않는다.

## 기준과 방법

- **기준:** tag `v1-final` = `2cc654f9`(PR #661 `feat/restart`의 head). `git archive`로 `crates/` · `src-tauri/` · `Cargo.*`를 풀어서 쟀다.
- **대상:** Rust 파일 166개, 82,136줄. crate 다섯 개: `atelier-core`, `atelier-acp`, `atelier-cli`, `atelier-test-bridge`, `src-tauri`(package 이름 `atelier-app`, 아래에서는 app).
- **들고 갈 범위**(ticket 질문 기준): core 전체, acp 전체, app의 `pty.rs` · `processes/` · `shells.rs`. 나머지는 비교를 위해 함께 쟀다.
- **도구:** 이 문서 옆의 [`v1-code-measure/measure.py`](v1-code-measure/measure.py)와 [`report.py`](v1-code-measure/report.py). 정적 계수만 했고 `cargo test`는 돌리지 않았다. 다시 재려면 다음을 실행한다.

  ```sh
  mkdir -p /tmp/v1 && git archive v1-final Cargo.toml Cargo.lock crates src-tauri | tar -x -C /tmp/v1
  python3 -I docs/research/v1-code-measure/measure.py /tmp/v1 > /tmp/v1-out.json
  python3 -I docs/research/v1-code-measure/report.py /tmp/v1-out.json
  ```

  §2.6의 command 분류, §3.1의 production 전용 표식, §4.3의 TS 쪽 읽기, §6의 macOS 전용 test는 위 스크립트 밖에서 짧은 일회성 스크립트와 `git grep`으로 셌다.

**정의**

| 낱말 | 뜻 |
|---|---|
| 전체 줄 | 파일의 줄 수(`wc -l`과 같음) |
| comment 줄 | 공백을 뺀 첫 글자가 `//`인 줄(`///` · `//!` 포함). 코드 뒤에 붙은 comment는 세지 않았다 |
| test 줄 | `#[cfg(test)]` 또는 `#[cfg(all(test, …))]` 바로 뒤의 `mod … { }` 블록, `tests/` 폴더, test 지원 파일(`fakes/`, `bin/fake-*`, `testkit.rs`, `*/tests.rs`) |
| production 줄 | 전체 줄 − test 줄 |
| `pub` 항목 | test 밖에서 `pub fn/struct/enum/trait/type/const/static/mod/use`로 시작하는 줄. impl 안의 `pub fn`(method)도 센다. `pub(crate)`는 세지 않는다 |
| 인용 | comment 줄 안에서 아래 정규식이 맞은 횟수: `#\d{2,4}`, `결정 N`, `티켓 N`, `restart 0N`, `스펙`, `§N`, `S27`·`U3` 같은 번호, `three-axes`, `스토리 N`, `구현 결정`, `워크플로 티켓/§/관문`, `codex-ds` |

## 요약

1. **production은 33,178줄, test는 48,958줄이다(60%).** 들고 갈 범위만 보면 production 27,597줄(core 9,182 · acp 12,686 · pty·processes·shells 5,729), test 40,994줄이다. `#[test]`는 1,452개, `#[ignore]`는 0개다.
2. **comment가 많다.** production 줄 가운데 빈 줄을 뺀 것의 23~40%가 comment다. app의 pty·processes·shells가 40%로 가장 높다.
3. **crate 의존은 한 방향이다.** cli → core, acp → core, app → core + acp, test-bridge → core. core와 acp는 Tauri를 쓰지 않는다. acp는 화면에 `std::sync::mpsc::Receiver<HostEvent>`로 event를 넘긴다.
4. **app에서 Tauri에 닿는 곳은 몇 군데에 모여 있다.** `commands.rs`의 `#[tauri::command]` 97개, `lib.rs`의 Builder(`.manage` 4개, 메뉴, `generate_handler!`), 그리고 `AppHandle`로 event를 내는 함수 5개(`thread::announce`, `pty::announce_ends`, `pty::watch_running`, `watcher::start`, `shells::watch`)와 PTY 출력을 흘리는 `Channel<InvokeResponseBody>` 하나다. **`processes/` 20개 파일(production 4,135줄)은 Tauri를 한 줄도 쓰지 않는다.**
5. **OS 전용 production 코드는 app의 `processes/`에 몰려 있다.** macOS의 libproc · mach · `sysctl` 호출(`proc_pidinfo`, `proc_listallpids`, `host_statistics64`, `KERN_PROCARGS2` 등)이 있다. 이 파일들에는 `cfg(not(target_os = "macos"))` stub이 있다. 하지만 stub은 `None`이나 빈 값을 돌려줄 뿐이라 seam이라기보다 Linux CI를 컴파일시키는 장치다. **acp의 `process.rs`(`setsid` · `killpg` · `waitid`), `thread_tools.rs`(Unix socket), `login_env.rs`(`getpwuid_r`)와 app의 `processes/ending.rs`(`kill` · `killpg`)에는 `cfg`가 없다.** 그래서 Unix가 아닌 곳에서는 컴파일되지 않는다.
6. **소스 글자를 읽는 test는 세 갈래다.** (a) Rust가 Rust 소스 · manifest를 `include_str!`로 읽는 곳이 9개 파일에 109곳 있다. 그중 84곳이 test-bridge의 소스 표다. (b) Rust test가 TS 소스를 읽는 곳이 3개 파일에 있다. (c) TS test가 Rust 소스를 읽는 곳이 9개 파일에 있고, 읽는 Rust 파일은 12개다. 이와 별개로 TS · e2e 14개 파일이 acp의 `tests/records/*.jsonl`을 공용 fixture로 읽는다.
7. **comment의 인용은 3,731번이다(2,443줄).** 낱말 "스펙"만 맞은 것을 빼면 3,160번이다. acp가 1,442번, app이 1,474번이다. 가장 많은 파일은 `pty.rs`(222), `host/thread.rs`(193), `commands.rs`(171)다.
8. **macOS에서만 도는 test는 48개다.** `processes/`에 31개, `pty.rs`에 16개, `shells.rs`에 1개가 있다.

## 1. 크기

### crate별

| crate | 파일 | 전체 줄 | production 줄 | 그중 code | 그중 comment | test 줄 | test 비율 | `#[test]` |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| core | 43 | 20,930 | 9,182 | 6,091 | 2,413 | 11,748 | 56% | 507 |
| acp | 73 | 31,581 | 12,686 | 9,014 | 2,634 | 18,895 | 60% | 424 |
| cli | 13 | 4,840 | 1,307 | 915 | 295 | 3,533 | 73% | 115 |
| test-bridge | 1 | 723 | 415 | 289 | 103 | 308 | 43% | 8 |
| app: pty · processes · shells | 23 | 16,080 | 5,729 | 3,140 | 2,106 | 10,351 | 64% | 236 |
| app: 그 밖 | 13 | 7,982 | 3,859 | 2,262 | 1,273 | 4,123 | 52% | 162 |
| **합** | 166 | 82,136 | 33,178 | 21,711 | 8,824 | 48,958 | 60% | 1,452 |

### core의 module

| module | 전체 줄 | production 줄 | `pub` 항목 | test 줄 | `#[test]` | 인용 |
|---|---:|---:|---:|---:|---:|---:|
| layout/ (11개 파일) | 4,833 | 1,924 | 46 | 2,909 | 102 | 88 |
| works | 3,770 | 1,283 | 27 | 2,487 | 106 | 75 |
| search | 1,732 | 561 | 4 | 1,171 | 56 | 130 |
| service | 1,306 | 863 | 31 | 443 | 31 | 30 |
| threads | 950 | 530 | 25 | 420 | 16 | 63 |
| worktree_watch | 748 | 298 | 2 | 450 | 18 | 15 |
| worktree | 727 | 307 | 5 | 420 | 18 | 14 |
| changes | 673 | 301 | 6 | 372 | 17 | 18 |
| store | 671 | 505 | 21 | 166 | 11 | 39 |
| git | 652 | 503 | 5 | 149 | 8 | 11 |
| pr | 601 | 299 | 6 | 302 | 9 | 21 |
| reading_scope | 575 | 230 | 11 | 345 | 14 | 11 |
| worktree_file | 463 | 147 | 2 | 316 | 17 | 18 |
| mention | 374 | 128 | 2 | 246 | 9 | 2 |
| work | 259 | 152 | 7 | 107 | 8 | 9 |
| atomic | 228 | 175 | 2 | 53 | 4 | 6 |
| recent | 217 | 104 | 1 | 113 | 7 | 11 |
| records | 181 | 163 | 10 | 18 | 1 | 21 |
| lib | 154 | 154 | 29 | 0 | 0 | 42 |
| paths | 151 | 120 | 14 | 31 | 3 | 17 |
| order | 137 | 137 | 0 | 0 | 0 | 4 |
| policy_file | 132 | 76 | 4 | 56 | 3 | 4 |
| project | 128 | 83 | 4 | 45 | 5 | 0 |
| attachments | 86 | 47 | 2 | 39 | 2 | 4 |
| aside | 68 | 68 | 0 | 0 | 0 | 6 |
| slug | 46 | 24 | 1 | 22 | 3 | 0 |
| tests/ (7개 파일) | 1,068 | 0 | 0 | 1,068 | 39 | 16 |

### acp의 module

| module | 전체 줄 | production 줄 | `pub` 항목 | test 줄 | `#[test]` | 인용 |
|---|---:|---:|---:|---:|---:|---:|
| host/ (14개 파일) | 7,889 | 6,327 | 79 | 1,562 | 56 | 616 |
| translator/ (5개 파일) | 4,269 | 1,805 | 3 | 2,464 | 75 | 145 |
| policy/ (2개 파일) | 1,669 | 1,029 | 1 | 640 | 16 | 45 |
| runtime | 1,085 | 1,058 | 2 | 27 | 1 | 69 |
| thread_tools | 1,013 | 835 | 2 | 178 | 8 | 80 |
| records | 410 | 348 | 1 | 62 | 2 | 40 |
| past | 302 | 171 | 0 | 131 | 7 | 5 |
| login_env | 279 | 279 | 2 | 0 | 0 | 6 |
| life | 219 | 186 | 0 | 33 | 2 | 4 |
| login | 207 | 207 | 1 | 0 | 0 | 14 |
| discovery | 138 | 138 | 5 | 0 | 0 | 12 |
| quote | 120 | 76 | 2 | 44 | 2 | 10 |
| process | 99 | 99 | 0 | 0 | 0 | 1 |
| tested · lib · attachments · redact | 128 | 115 | 11 | 13 | 1 | 16 |
| bin/thread-tools · bin/claude-translator | 13 | 13 | 0 | 0 | 0 | 2 |
| fakes/ · bin/fake-* (test 지원) | 3,278 | 0 | 0 | 3,278 | 0 | 126 |
| tests/ (28개 파일) | 10,463 | 0 | 0 | 10,463 | 254 | 251 |

`fakes/`는 crate의 module 나무에 들지 않는다. `bin/fake-claude` · `bin/fake-codex` · `bin/fake-acp-agent`가 `#[path]`로 가져다 쓴다. 이 bin들은 `src/bin/` 자동 발견으로 acp crate의 bin이 된다.

### app의 module

| module | 전체 줄 | production 줄 | `pub` 항목 | test 줄 | `#[test]` | 인용 | Tauri 줄(production) |
|---|---:|---:|---:|---:|---:|---:|---:|
| **processes/** (20개 파일) | 10,455 | 4,135 | 173 | 6,320 | 148 | 596 | **0** |
| **pty** | 3,748 | 1,246 | 19 | 2,502 | 49 | 222 | 4 |
| **shells** (+ shells/testkit) | 1,877 | 348 | 14 | 1,529 | 39 | 68 | 2 |
| hooks | 2,629 | 934 | 22 | 1,695 | 65 | 112 | 0 |
| commands | 1,388 | 1,160 | 0 | 228 | 6 | 171 | 173 |
| lib | 1,311 | 587 | 2 | 724 | 35 | 141 | 14 |
| watcher | 602 | 297 | 1 | 305 | 13 | 37 | 3 |
| settings | 586 | 232 | 9 | 354 | 19 | 39 | 0 |
| startup | 500 | 189 | 11 | 311 | 10 | 20 | 0 |
| terminate | 256 | 143 | 3 | 113 | 3 | 7 | 7 |
| quit | 235 | 135 | 10 | 100 | 4 | 14 | 0 |
| thread | 213 | 80 | 8 | 133 | 5 | 29 | 2 |
| webview | 108 | 85 | 2 | 23 | 1 | 5 | 5 |
| main · build | 20 | 17 | 0 | 3 | 0 | 5 | 0 |
| tests/top_terminal | 134 | 0 | 0 | 134 | 1 | 8 | 0 |

"Tauri 줄"은 test 밖 code 줄 가운데 `tauri::`, `AppHandle`, `Emitter`, `Manager`, `WebviewWindow`, `tauri_plugin_*`, `#[tauri::command]`이 들어간 줄의 수다.

`processes/`의 production 줄을 파일별로 보면 verdict 524, ending 494, summary 392, metrics 398, instances 365, screen 313, service 259, cleanup_log 239, mod 185, snapshot 180, machine 172, procargs 168, webkit 94, shell_key 83, breakdown 78, apps 71, exceptions 47, runtime_key 42, clock 31이다. testkit은 test 지원 파일이다.

## 2. 의존

### 2.1 crate 사이

```
atelier-cli ─────┐
atelier-acp ─────┼──▶ atelier-core
atelier-test-bridge ┘        ▲
src-tauri (atelier-app) ─────┴── + atelier-acp
```

- core의 외부 의존은 serde, serde_yaml_ng, thiserror, dirs, chrono, icu_normalizer뿐이다.
- acp는 agent-client-protocol `~2.0`, futures, libc, uuid를 쓴다. tokio를 쓰지 않고 `std::thread`와 채널로 짓는다.
- cli는 rmcp(MCP server), tokio(`rt` · `io-std`), clap을 쓴다.
- app은 tauri(`protocol-asset` 기능), plugin 넷(opener, notification, dialog, clipboard-manager), notify-debouncer-mini, portable-pty, libc, toml을 쓴다. macOS에서만 objc2를 쓴다.
- test-bridge는 Cargo 의존으로는 core만 쓴다. 하지만 `include_str!`로 app · cli · core의 소스 80개 파일과 manifest 3개를 읽는다(§4).

### 2.2 core의 public API를 누가 쓰나

core의 `lib.rs`는 module을 모두 비공개로 두고, 이름 213개를 `pub use`로 다시 내보낸다(module 24곳). 아래 표의 숫자는 각 crate가 test 밖 code에서 그 module의 이름을 몇 개 쓰는지다.

| core module | 내보낸 이름 | acp | cli | test-bridge | app |
|---|---:|---:|---:|---:|---:|
| layout | 36 | 2 | 7 | 7 | 13 |
| service | 28 | 14 | | 6 | 12 |
| works | 26 | 6 | 11 | 12 | 15 |
| store | 21 | 9 | 6 | 11 | 15 |
| threads | 17 | 16 | | | 2 |
| paths | 14 | 5 | 5 | 6 | 11 |
| reading_scope | 10 | 3 | | 1 | 2 |
| records | 7 | 3 | | | |
| changes | 6 | | | 2 | 4 |
| pr | 6 | 6 | | | 1 |
| work | 6 | 1 | 1 | | 1 |
| git | 5 | 1 | | | |
| worktree | 5 | | | 2 | 3 |
| policy_file | 4 | 3 | | | |
| project | 4 | 2 | | | 1 |
| search | 4 | | | 2 | 3 |
| atomic | 2 | | | | 1 |
| attachments | 2 | 2 | | 1 | 2 |
| mention | 2 | | | 1 | 2 |
| worktree_file | 2 | | | 1 | 2 |
| worktree_watch | 2 | | | | 2 |
| lib (`Error`, `Result`) | 2 | 1 | 1 | 1 | 1 |
| recent | 1 | | | 1 | 1 |
| slug | 1 | | | | |

- app이 core를 쓰는 곳은 거의 `commands.rs`다(이름 87개). 나머지는 `watcher.rs` 7개, `pty.rs` · `settings.rs` · `processes/{cleanup_log,instances}.rs` 각 2개, `startup.rs` · `thread.rs` · `hooks.rs`(3개) 정도다.
- `threads`와 `policy_file` · `records` · `git` · `pr`은 사실상 acp가 쓴다.

### 2.3 acp의 public API

- 입구는 `ConversationHost` 하나다. 그 아래의 runtime · translator · discovery는 module 밖으로 나오지 않는다(`lib.rs` 37줄).
- app이 쓰는 acp 이름은 26개다. 18개는 `commands.rs`, 6개는 `thread.rs`(`ConversationHost`, `HostEvent`, `ShellSource`, `TranslatorCommand`, 두 `*_MODE` 상수), 4개는 `main.rs`가 쓴다. `processes/`는 `RUNTIME_KEY_ENV`(`mod.rs` · `runtime_key.rs`)와 `ConversationHost`(`verdict.rs`)를 쓴다.
- **event는 이미 UI를 모른다.** `ConversationHost`는 `HostEvent`를 `mpsc::Receiver`로 내보낸다. `thread::announce(AppHandle, Receiver<HostEvent>)`가 그것을 받아 Tauri event 6개(`thread:record`, `thread:chunk`, `thread:queue`, `thread:list`, `thread:engine`, `work:writing`)로 바꾼다.
- `main.rs`는 Tauri보다 먼저 두 mode를 가른다. `run_claude_translator`(Claude 변환기)와 `run_thread_tools`(Thread 도구 relay)다. 앱 실행 파일이 자기 자신을 이 mode로 다시 띄운다.

### 2.4 app 안의 module 사이

test 밖 code에서 `crate::<module>`로 부르는 것만 셌다(`lib.rs`의 `mod` 선언 경로는 빼고).

| module | 부르는 module |
|---|---|
| commands | hooks, processes, pty, quit, settings, shells, startup |
| pty | processes, settings, shells |
| shells | processes |
| settings | processes |
| startup | processes, pty |
| thread | processes |
| webview | processes, `MAIN_WINDOW` |
| terminate | quit, `MAIN_WINDOW` |
| processes/service | settings |
| hooks | shells |
| processes/* (나머지) | 서로만 부른다 |

들고 갈 셋(pty · processes · shells)이 앱 안에서 밖으로 부르는 module은 `settings`(process 예외 목록 읽기)뿐이다. crate 밖으로는 core 이름 3개(`data_root`, `expand_home`, `write_json_atomically`)와 acp 이름 2개(`ConversationHost`, `RUNTIME_KEY_ENV`)를 쓴다.

### 2.5 Tauri에서 떼어 낼 때 끊을 곳

| 파일 | Tauri에 닿는 것 | 하는 일 |
|---|---|---|
| `commands.rs` | `#[tauri::command]` 97개, `State<…>`, `AppHandle` | 화면의 `invoke`를 core · acp · pty · processes에 위임한다 |
| `lib.rs` | `Builder`, `.manage` 4개(`PtyPool`, `ProcessService`, 시작 보고, `ConversationHost`), `generate_handler!`, 메뉴, `emit` 3개 | 조립. Thread 엔진 · PTY pool · process service가 여기서 Tauri 프로세스 안에 산다 |
| `thread.rs` | `announce(AppHandle, Receiver<HostEvent>)` | acp event 6개 중계 |
| `pty.rs` | `spawn(…, on_frame: Channel<InvokeResponseBody>)`, `announce_ends(AppHandle)`, `watch_running(AppHandle)` | PTY 출력 stream, `processes:ended` · `pty:running` event |
| `watcher.rs` | `start(AppHandle, Arc<ConversationHost>)` | `~/.atelier/{projects,services,works,layouts,threads}`와 worktree 감시. event 5개(`projects:changed`, `services:changed`, `works:changed`, `worktree:changed`, `layouts:changed`) |
| `shells.rs` | `watch(AppHandle, dir, prefix)` | shell hook 신호 감시 → `shell:attention` |
| `quit.rs` · `terminate.rs` | `app:quit-requested`, objc2로 `applicationShouldTerminate:` 붙이기 | 앱 종료 확인(desktop 전용) |
| `webview.rs` · `processes/webkit.rs` | `AppHandle` → WebContent pid, `dlsym` | 앱 자기 webview 프로세스를 process 화면에 싣는다(desktop 전용) |

event 이름은 모두 17개다. 데몬 쪽으로 갈 것이 14개(thread 6, watcher 5, pty 2, shells 1), desktop에 남을 것이 3개(`app:quit-requested`, `settings:open`, `hotkey:menu`)다.

### 2.6 `#[tauri::command]` 97개를 위임 대상으로 나누면

`commands.rs`의 test 밖 함수 몸에서 부르는 대상을 이름으로 찾아 나눴다.

| 위임 대상 | 수 | 예 |
|---|---:|---|
| core | 44 | `list_projects`, `create_project`, `relocate_project`, `list_services`, … |
| acp host | 23 | `thread_start`, `thread_send`, `thread_stop`, `thread_reconnect`, … |
| acp host + core | 7 | `thread_list`, `thread_set_model`, `thread_work_prs`, … |
| pty | 7 | `pty_spawn`, `pty_write`, `pty_resize`, `pty_kill`, `pty_close_check(s)`, `pty_first_input` |
| processes | 5 | `processes_snapshot`, `processes_summary`, `processes_trend`, `processes_cleanup_log`, `default_process_exceptions` |
| pty + processes | 1 | `processes_end` |
| core + 앱 자체 | 3 | `open_project_folder`, `open_work_folder`, `open_archived_spec_folder` |
| settings | 2 | `read_settings`, `write_settings` |
| hooks (+ shells) | 3 | `agent_hooks`, `install_agent_hooks`, `uninstall_agent_hooks` |
| quit · startup | 2 | `quit_app`, `startup_report` |

`commands.rs`는 production 1,160줄 가운데 173줄이 Tauri 줄이다.

## 3. OS 전용 코드

### 3.1 production code

| 파일 | 무엇 | `cfg`로 막혔나 | 다른 OS에서 |
|---|---|---|---|
| core `git.rs` · `changes.rs` · `worktree.rs` · `worktree_watch.rs` | `Command::new("git")` 9곳 | 아니오 | `git`이 PATH에 있으면 돈다 |
| core `pr.rs` | `Command::new("gh")` | 아니오 | `gh`가 PATH에 있으면 돈다 |
| core `layout/store.rs` | `MetadataExt`(dev, ino)로 파일 정체 확인 | `cfg(unix)` / `cfg(not(unix))` | 이름을 NFC로 맞추고 대소문자를 접어 견준다. **유일하게 갖춰진 fallback이다** |
| acp `process.rs` | `CommandExt::pre_exec` + `libc::setsid`, `killpg(SIGKILL)`, `waitid(WNOWAIT)` | **아니오** | 컴파일되지 않는다 |
| acp `thread_tools.rs` | `UnixListener` · `UnixStream`(Thread 도구 relay ↔ host), `DirBuilderExt` · `PermissionsExt`(0o700 폴더) | **아니오** | 컴파일되지 않는다 |
| acp `login_env.rs` | `getpwuid_r`로 login shell 찾기, `/bin/sh` · `/usr/bin/printf`, `OsStrExt` | **아니오** | 컴파일되지 않는다 |
| acp `discovery.rs` | `PermissionsExt`로 실행 비트 확인 | **아니오** | 컴파일되지 않는다 |
| app `pty.rs` | `portable_pty`(이미 여러 OS 지원), `libc::proc_name`, `libc::access(X_OK)`, `OsStrExt` | `proc_name`만 `cfg(macos)` | `proc_name` stub은 `None`. `access`는 막히지 않았다 |
| app `shells.rs` | `PermissionsExt`, zsh hook script 두 개(`hooks/atelier-hook.zsh`, `atelier-hook.py`)를 `include_str!`로 싣는다 | 아니오 | zsh에 기댄다 |
| app `processes/snapshot.rs` | `proc_listallpids`, `proc_pidinfo(PROC_PIDTBSDINFO)` | `cfg(macos)` + stub | 빈 snapshot |
| app `processes/metrics.rs` | `proc_pid_rusage`, `proc_pidinfo(PROC_PIDLISTFDS)`, `proc_pidfdinfo`, `mach_timebase_info` | `cfg(macos)` + stub | 측정 없음 |
| app `processes/machine.rs` | `host_statistics(64)`, `mach_host_self`, `sysctlbyname` | `cfg(macos)` + stub | `None` |
| app `processes/procargs.rs` | `sysctl(KERN_PROCARGS2)` | `cfg(macos)` + stub | `None` |
| app `processes/webkit.rs` | `dlsym(RTLD_DEFAULT, …)`로 WebKit 함수 찾기 | `cfg(macos)` + stub | 없음 |
| app `processes/ending.rs` | `kill`, `killpg`, `SIGTERM` · `SIGHUP` · `SIGKILL`, `getpgrp` | **아니오** | 컴파일되지 않는다 |
| app `terminate.rs` · `webview.rs` | objc2 | `cfg(macos)` + stub | 없음(desktop 전용) |
| app `lib.rs` | macOS 메뉴 | `cfg(macos)` | |

- 지도에 적힌 알려진 곳(libc `setsid` · `killpg`, PTY, Unix socket)은 모두 맞다. 여기에 더해 **macOS libproc · mach**(processes 5개 파일), **`getpwuid_r` login shell 찾기**, **zsh hook**, **`git` · `gh` CLI**, **objc2**(desktop 전용)가 있다.
- Unix socket은 데몬 transport가 아니다. acp `thread_tools.rs`의 Thread 도구 relay(MCP 도구 ↔ host)다.
- `unsafe` 글자가 든 줄(test · comment 포함)은 `processes/metrics.rs` 12, `snapshot.rs` 8, `machine.rs` 8, `terminate.rs` 5, acp `process.rs` 5, `webkit.rs` · `ending.rs` 각 4, `webview.rs` · `shells.rs` · acp `login_env.rs` 각 3개다.

### 3.2 test code

- `std::os::unix::fs::symlink`와 `PermissionsExt`가 core · acp test에 흔하다(core 7개 파일, acp 8개 파일).
- acp `tests/common/mod.rs`는 `setsid` · `killpg` · `ps`를 쓴다. `fakes/receipts.rs`는 `signal` · `getsid`를 쓴다.
- app `processes/testkit.rs`는 `setsid` · `mmap` · `clock_gettime`으로 진짜 자식 프로세스를 만들어 잰다. `shells.rs` test는 `flock` · `setrlimit(RLIMIT_NPROC)` · `/bin/zsh`를 쓴다.
- macOS에서만 도는 test는 48개다. test 하나에 `cfg(target_os = "macos")`가 붙은 것과, `cfg(all(test, target_os = "macos"))` module(`ending` · `snapshot` · `metrics` · `machine`의 인라인 module, `processes/testkit.rs`) 안에 있는 것을 겹치지 않게 셌다. 파일별로는 `pty.rs` 16, `processes/metrics.rs` 9, `ending.rs` 5, `service.rs` 4, `snapshot.rs` 3, `machine.rs` 3, `webkit.rs` 2, `testkit.rs` 2, `instances.rs` · `shell_key.rs` · `procargs.rs` · `shells.rs` 각 1이다.

## 4. 소스 글자를 읽는 test

### 4.1 Rust가 Rust 소스 · manifest를 읽는다: 9개 파일, 109곳

| 파일 | 곳 | 읽는 것 | 무엇을 지키나 |
|---|---:|---|---|
| test-bridge `main.rs` | 84 | `APP_SOURCES` 34 · `CLI_SOURCES` 10 · `CORE_SOURCES` 36 표, `lib.rs` 한 번 더, manifest 3(app · cli · acp) | bridge가 등록된 command를 빠짐없이 덮는다, 배포 crate가 bridge에 의존하지 않는다, 소스 표가 폴더 전체를 덮는다, thread command는 bridge로 못 탄다, `quit_app`만 확인을 세운다 |
| app `lib.rs` | 13 | `lib.rs` 5, `main.rs` 2, `thread.rs` 2, acp `bin/*.rs` 2, `capabilities/default.json` 2 | 메뉴에 손으로 적은 가속키가 없다, entry point가 Tauri 전에 변환기 · relay로 갈린다, `.manage`가 있다, clipboard · 알림 권한 |
| app `commands.rs` | 3 | `commands.rs` 2, `lib.rs` | thread command는 한 길로 엔진에 간다, 등록 이름 |
| app `pty.rs` | 3 | `pty.rs`, `processes/service.rs`, `settings.rs` | 예외 목록을 verdict마다 새로 읽는다 |
| app `terminate.rs` | 2 | `../../Cargo.lock`, `terminate.rs` | tao 판이 조사한 판과 같다 |
| app `startup.rs` · `thread.rs` · `processes/mod.rs` · `processes/service.rs` | 각 1 | 자기 파일 | 정리 순서, runtime key 표식 등 |

- 이 test들은 함수 몸을 글자로 잘라 보는 도우미에 기댄다. `body_of`, `without_comment_lines`, `command_body`, `fn_source`, `method_body`, `service_method`, `run_source`, `setup_source`, `builder_source`가 있다.
- `processes/testkit.rs`의 `every_marker_number_is_given_once`는 `src/` 아래 `.rs` 파일을 모두 `read_dir`로 훑는다.

### 4.2 Rust test가 TS 소스를 읽는다: 3개 파일

- core `layout/builtin.rs`: `src/features/works/spec-icons.ts`의 `SPEC_ICONS` 표
- cli `mcp/layout_tools.rs`: 같은 `spec-icons.ts`
- cli `mcp/instructions.rs`: `src/features/works/refs.ts`, `SidebarWorkList.tsx`, `WorksPage.tsx`

### 4.3 TS test가 Rust 소스를 읽는다: 9개 파일, Rust 파일 12개

| TS test | 읽는 Rust 파일 |
|---|---|
| `src/tauri-commands.test.ts` | app `lib.rs`(`generate_handler!`), `commands.rs` |
| `src/features/projects/core-errors.test.ts` | core `lib.rs`, acp `host.rs` |
| `src/features/thread/chips.test.ts` | acp `policy.rs` |
| `src/features/thread/events.test.ts` | app `thread.rs` |
| `src/components/shell/processes-ended.test.ts` | app `pty.rs` |
| `src/components/shell/quit-request.test.ts` | app `quit.rs` |
| `src/features/processes/cleanup-log.test.ts` | app `processes/cleanup_log.rs` |
| `src/features/terminal/shell-attention.test.ts` | app `hooks.rs` |
| `src/features/terminal/shell-registry.test.ts` | app `lib.rs`, `pty.rs`, `shells.rs` |

대개 event 이름, error code, command 이름을 두 언어 사이에서 맞추려는 test다. 이와 별개로 TS · e2e 14개 파일이 acp의 `tests/records/*.jsonl`을 공용 fixture로 읽는다.

### 4.4 참고: 데이터를 싣는 정상 `include_str!`

45곳이다. acp `fakes/claude_replay.rs` 32, `fakes/codex_replay.rs` 5, `translator/machine/tests.rs` 2, core `layout/builtin.rs`의 `expected/atelier.txt`, cli `tests/mcp_server.rs`의 `expected/spec-layout-format.txt`, app `shells.rs`의 hook script 2, app `lib.rs`의 `src/lib/hotkeys.json`(production이 프런트와 같은 표를 쓴다), acp `tests/common`의 `scripts/evidence-dir.json`이다.

## 5. 외부 스펙 인용 comment

comment 줄 14,795줄 가운데 인용이 맞은 줄은 2,443줄이고, 맞은 횟수는 3,731번이다.

| 무늬 | 횟수 |
|---|---:|
| `티켓 N` · `티켓 0N` · `restart 0N` | 1,098 |
| `S27` · `U3` 같은 번호 | 721 |
| 낱말 "스펙" | 610 |
| `결정 N` | 543 |
| `§N` | 356 |
| `three-axes` | 202 |
| `스토리 N` | 133 |
| `구현 결정` · `워크플로 티켓/§/관문` · `codex-ds` | 70 |
| `#123` | 37 |

| crate | 인용 수(줄) |
|---|---:|
| core | 675 (499) |
| acp | 1,442 (919) |
| cli | 90 (73) |
| test-bridge | 50 (33) |
| app | 1,474 (919) |

많은 파일: `pty.rs` 222, acp `host/thread.rs` 193, `commands.rs` 171, app `lib.rs` 141, acp `host.rs` 134, core `search.rs` 130, `processes/verdict.rs` 118, `hooks.rs` 112, acp `translator/machine.rs` 86, acp `thread_tools.rs` 80.

지도의 진단 사실에는 "약 1,600번"이라고 적혀 있다. 그 수를 어떻게 셌는지는 남아 있지 않다. 이 문서의 수는 위 정규식으로 Rust comment만 센 것이다.

## 6. test 수

| crate | `src/` 안(인라인) | test 지원 파일 | `tests/` | 합 |
|---|---:|---:|---:|---:|
| core | 468 (36개 파일) | | 39 (7개 파일) | 507 |
| acp | 95 (36개 파일) | 75 (`translator/machine/tests.rs`) | 254 (28개 파일) | 424 |
| cli | 15 | | 100 (3개 파일) | 115 |
| test-bridge | 8 | | | 8 |
| app | 392 | 5 (testkit 2개) | 1 | 398 |

- module별 수는 §1의 표에 있다. 들고 갈 범위에서는 core 507, acp 424, `processes/` 148, `pty` 49, `shells` 39개다.
- acp 통합 test는 진짜 프로세스를 띄운다. `bin/fake-claude` · `fake-codex` · `fake-acp-agent`를 임시 PATH에 `claude` · `codex`라는 이름의 링크로 두고, 녹음한 stream-json · ACP 원문(claude 2.1.309 · 2.1.316, codex-acp 2.2.2)을 되감는다.
- core · acp 통합 test 다수가 진짜 `git`을 부른다.
- `#[ignore]`는 하나도 없다.

## 7. 결정에 넘기는 사실

선택지가 아니라 결정을 내릴 때 볼 사실이다.

**[저장소 배치](https://github.com/Broco98/atelier/issues/670)**

- 들고 갈 셋(pty · processes · shells)은 production 5,729줄이다. 이 셋이 Tauri에 닿는 곳은 `AppHandle` 함수 3개(`announce_ends`, `watch_running`, `shells::watch`)와 `Channel` 하나뿐이다. 앱 안에서 부르는 module은 `settings` 하나다.
- `hooks.rs`(production 934줄, `~/.claude/settings.json`과 Codex TOML에 hook을 깔고 걷는다)와 `settings.rs`도 Tauri를 쓰지 않는다.
- test-bridge의 소스 표와 TS test 9개는 Rust 파일 경로를 글자로 적는다. 파일을 옮기면 이것들이 함께 깨진다.

**[OS seam](https://github.com/Broco98/atelier/issues/671)**

- `cfg` 없이 Unix에 기대는 production 파일은 acp 4개(`process`, `thread_tools`, `login_env`, `discovery`)와 app 1개(`processes/ending`)다. 이 파일들은 Unix가 아닌 곳에서 컴파일되지 않는다.
- `cfg(not(macos))` stub이 있는 파일은 8개다(processes 5, pty, terminate, webview). stub은 값을 비워 돌려줄 뿐이다.
- 갖춰진 fallback은 core `layout/store.rs`의 파일 정체 확인 하나다.
- PTY는 이미 portable-pty 위에 있다. PTY에서 OS에 기대는 것은 `proc_name`과 `access(X_OK)`뿐이다.

**[데몬 API의 모양](https://github.com/Broco98/atelier/issues/672)**

- 지금 화면이 부르는 command는 97개다(core 44, acp 30, pty 8, processes 5, …). 데몬으로 갈 event는 14개다.
- acp는 이미 `Receiver<HostEvent>`로 event를 낸다.

**[Runtime을 Registry에서 받아 띄우는 방법](https://github.com/Broco98/atelier/issues/681)**

- v1에서 Runtime을 잇는 code는 acp에 있다. production 줄로 `runtime.rs` 1,058, `translator/` 1,805, `login_env.rs` 279, `login.rs` 207, `discovery.rs` 138, `process.rs` 99줄이다.
- **v1 변환기를 들고 가는 비용:** `translator/`는 production 1,805줄에 test 2,464줄(`#[test]` 75개)이 붙는다. 여기에 test 지원인 `bin/fake-claude.rs` 603줄과 `fakes/claude_replay.rs` 646줄, 녹음한 claude CLI 2.1.309 · 2.1.316 원문 fixture 32개가 더해진다. 변환기는 앱 실행 파일의 mode(`CLAUDE_TRANSLATOR_MODE`)로 돈다. `main.rs`가 Tauri보다 먼저 이 mode를 가른다.
- `runtime.rs`는 crate의 `AcpAgent`로 띄우지 않는다. env를 통째로 바꾸고, 자식을 `setsid`로 새 session에 둔다(`process.rs`). 끌 때는 `killpg`로 group째 끈다. ACP crate는 `agent-client-protocol ~2.0`에 묶여 있다. 2.2.0이 schema 1.9.1을 끌어오기 때문이고, `initialize` 같은 요청은 날 JSON으로 보낸다.
- Runtime 실행 파일은 login shell의 PATH에서 찾는다(`discovery.rs`). Finder에서 띄운 앱은 launchd의 빈약한 env를 받으므로, `login_env.rs`가 `getpwuid_r`로 login shell을 찾고 그 shell이 찍은 env를 읽는다. 데몬이 launchd job으로 돌면 같은 문제를 만난다.
- 로그인 확인은 Runtime 명령으로 한다. Claude는 `claude auth status --json`, Codex는 `codex login status`의 exit code를 본다. 로그인 명령은 앱이 띄우지 않고 Terminal에 새 shell을 열어 친다. host는 ACP `authenticate`를 부르지 않고, Claude 변환기는 `initialize` 응답의 `authMethods`를 빈 목록으로 알린다(`translator/machine.rs`).
- Codex는 codex-acp로 잇는다. test fixture는 codex-acp 2.2.2 원문 5개이고, `bin/fake-acp-agent.rs`(1,615줄)가 그것을 되감는다.
- Runtime 프로세스에는 `RUNTIME_KEY_ENV`로 이번 실행의 key를 찍는다. app `processes/`가 이 key로 "이 앱이 띄운 Runtime"을 알아본다.

**[테스트 전략](https://github.com/Broco98/atelier/issues/675)**

- Rust 줄의 60%가 test다.
- 소스 글자를 읽는 test는 app과 test-bridge에 몰려 있다(Rust→Rust 109곳 가운데 109곳 모두). core와 acp의 production code에는 그런 test가 없다(core `layout/builtin.rs`의 TS 읽기 하나를 빼고).
- macOS에서만 도는 test 48개는 `processes/`(31)와 `pty.rs`(16), `shells.rs`(1)에 있다. Linux CI에서는 돌지 않는다.

## 확인하지 못한 것

- `cargo test`를 돌리지 않았다. `#[test]` 1,452개는 attribute를 센 수다. 지도의 "`cargo test` 1,291개 통과"는 develop `f303a1d1` 기준이고, `v1-final`은 그보다 뒤의 commit이다.
- `pub` 항목과 Tauri 줄, OS 표식은 정규식으로 셌다. 매크로가 만든 항목과 `use … as`로 이름을 바꾼 경우는 놓칠 수 있다.
- test 줄 경계는 rustfmt 들여쓰기에 기대어 찾았다. test 안의 raw string이 0열에 `}`를 두는 경우는 다음 item 앞의 `}`까지로 잡았다(`hooks.rs`에서 확인).
- TS 쪽은 Rust 파일을 읽는 test만 셌다. TS가 TS 소스를 읽는 test는 이 ticket의 범위 밖이다.
