# ACP Registry와 Runtime 연결

조사를 부른 티켓: #665 bot은 무엇인가 (지도 #663). 조사일: 2026-12-13.

이 문서는 사실과 선택지만 적는다. 「모든 ACP Runtime을 registry로 잇는다」를 어떻게 할지는 #665와 그 뒤 티켓이 정한다.

**말.** ACP에서 「agent」는 프로그램(Claude adapter, Codex adapter, Gemini CLI …)이다. 이 문서는 그 프로그램을 **Runtime (ACP가 agent라 부르는 것)**이라 부르고, 아래부터는 Runtime이라고만 쓴다. Atelier에서 「에이전트」는 Runtime 세션 하나와 그 대화를 말한다. ACP 원문의 이름(`agentCapabilities`, `agent.json`, 「Agent Auth」)은 원문 그대로 둔다. Runtime은 v1 `CONTEXT.md`에 있는 말이고, v2 `GLOSSARY.md`(develop `e137cf02`)에는 아직 항목이 없다. 프로젝트 · 프로젝트 그룹 · 작업공간 · scope · group folder · spec folder는 `GLOSSARY.md`를 따른다.

읽은 원본:

| 대상 | 원본 | 판 · 날짜 |
| --- | --- | --- |
| ACP Registry 저장소 | [`agentclientprotocol/registry`][reg], `git clone --depth 1` | [`0045f544`][reg] (2026-12-13) |
| Registry 배포본 | `https://cdn.agentclientprotocol.com/registry/v1/latest/registry.json`, curl | 2026-12-13 13:07 UTC에 받음. `last-modified` 02:57 UTC, release `v2026.12.13-0045f54`과 같다. 항목 47개 |
| Registry protocol matrix | 같은 저장소 [`.protocol-matrix/latest.md`][reg-matrix] · `latest.json` | 2026-12-12 20:47 UTC 실행분 |
| ACP 명세 | `agentclientprotocol/agent-client-protocol`, `git clone --depth 1` | [`6cfd016a`][spec] (2026-12-11). 앞 조사와 같은 커밋 |
| `agentclientprotocol/claude-agent-acp` | `git clone --depth 1` | [`c0afbf7f`][c] (2026-12-12), 0.117.1. 앞 조사와 같은 커밋 |
| `agentclientprotocol/codex-acp` | `git clone --depth 1` | [`56c0e719`][x] (2026-12-12), 2.14.1. 앞 조사와 같은 커밋 |
| Zed 소스 · 문서 | `zed-industries/zed` sparse clone: `docs/src/ai/external-agents.md`, `crates/project/src/agent_registry_store.rs` · `agent_server_store.rs`, `crates/agent_servers/src/acp.rs` · `acp/v1.rs`, `crates/acp_thread/src/auth_methods.rs` | [`42fb3094`][z] (2026-12-13) |
| Zed blog | [The ACP Registry is Live][z-blog] | 2026-01-28, Ben Brandt |
| JetBrains 문서 | [AI Assistant › Agent Client Protocol (ACP)][jb-doc] | AI Assistant 2026.3 판, last modified 2026-10-07 |
| JetBrains blog | `https://blog.jetbrains.com/ai/2026/01/acp-agent-registry/` | **403으로 읽지 못했다.** 이 글의 내용은 쓰지 않았다 |
| Atelier v1 | `git show v1-final:<path>` | `v1-final` = `2cc654f9` (2026-11-03). 이 worktree의 HEAD(`main` `55724147`)는 그보다 앞선 판이라 v1-final을 읽었다 |
| 앞 조사 | [`docs/research/agent-config-loading.md`][prev] (`research/agent-config-loading` 브랜치) | `028684ae` |

빌드하거나 Runtime을 띄운 것은 없다. registry.json과 판 고정 snapshot URL만 curl로 받았다. Gemini CLI를 비롯한 다른 Runtime의 소스는 읽지 않았다. 그 Runtime들은 registry 항목과 registry CI의 protocol matrix로만 적는다.

[reg]: https://github.com/agentclientprotocol/registry/tree/0045f544d71743b1e73014ff450f3bcc88bb5093
[reg-readme]: https://github.com/agentclientprotocol/registry/blob/0045f544d71743b1e73014ff450f3bcc88bb5093/README.md
[reg-format]: https://github.com/agentclientprotocol/registry/blob/0045f544d71743b1e73014ff450f3bcc88bb5093/FORMAT.md
[reg-auth]: https://github.com/agentclientprotocol/registry/blob/0045f544d71743b1e73014ff450f3bcc88bb5093/AUTHENTICATION.md
[reg-contrib]: https://github.com/agentclientprotocol/registry/blob/0045f544d71743b1e73014ff450f3bcc88bb5093/CONTRIBUTING.md
[reg-agents]: https://github.com/agentclientprotocol/registry/blob/0045f544d71743b1e73014ff450f3bcc88bb5093/AGENTS.md
[reg-schema]: https://github.com/agentclientprotocol/registry/blob/0045f544d71743b1e73014ff450f3bcc88bb5093/agent.schema.json
[reg-rschema]: https://github.com/agentclientprotocol/registry/blob/0045f544d71743b1e73014ff450f3bcc88bb5093/registry.schema.json
[reg-quarantine]: https://github.com/agentclientprotocol/registry/blob/0045f544d71743b1e73014ff450f3bcc88bb5093/quarantine.json
[reg-build]: https://github.com/agentclientprotocol/registry/blob/0045f544d71743b1e73014ff450f3bcc88bb5093/.github/workflows/build_registry.py
[reg-build-yml]: https://github.com/agentclientprotocol/registry/blob/0045f544d71743b1e73014ff450f3bcc88bb5093/.github/workflows/build-registry.yml#L119-L172
[reg-verify]: https://github.com/agentclientprotocol/registry/blob/0045f544d71743b1e73014ff450f3bcc88bb5093/.github/workflows/verify_agents.py
[reg-client]: https://github.com/agentclientprotocol/registry/blob/0045f544d71743b1e73014ff450f3bcc88bb5093/.github/workflows/client.py#L63-L112
[reg-client-init]: https://github.com/agentclientprotocol/registry/blob/0045f544d71743b1e73014ff450f3bcc88bb5093/.github/workflows/client.py#L236-L255
[reg-utils]: https://github.com/agentclientprotocol/registry/blob/0045f544d71743b1e73014ff450f3bcc88bb5093/.github/workflows/registry_utils.py#L15
[reg-matrix]: https://github.com/agentclientprotocol/registry/blob/0045f544d71743b1e73014ff450f3bcc88bb5093/.protocol-matrix/latest.md
[reg-claude]: https://github.com/agentclientprotocol/registry/blob/0045f544d71743b1e73014ff450f3bcc88bb5093/claude-acp/agent.json
[reg-codex]: https://github.com/agentclientprotocol/registry/blob/0045f544d71743b1e73014ff450f3bcc88bb5093/codex-acp/agent.json
[reg-gemini]: https://github.com/agentclientprotocol/registry/blob/0045f544d71743b1e73014ff450f3bcc88bb5093/gemini/agent.json
[spec]: https://github.com/agentclientprotocol/agent-client-protocol/tree/6cfd016aa671d049c7ae35a0354f09b68168050c
[maintainers]: https://github.com/agentclientprotocol/agent-client-protocol/blob/6cfd016aa671d049c7ae35a0354f09b68168050c/MAINTAINERS.md
[rfd-registry]: https://github.com/agentclientprotocol/agent-client-protocol/blob/6cfd016aa671d049c7ae35a0354f09b68168050c/docs/rfds/acp-agent-registry.mdx
[ann-registry]: https://github.com/agentclientprotocol/agent-client-protocol/blob/6cfd016aa671d049c7ae35a0354f09b68168050c/docs/announcements/acp-agent-registry-stabilized.mdx
[doc-registry]: https://github.com/agentclientprotocol/agent-client-protocol/blob/6cfd016aa671d049c7ae35a0354f09b68168050c/docs/get-started/registry.mdx
[updates]: https://github.com/agentclientprotocol/agent-client-protocol/blob/6cfd016aa671d049c7ae35a0354f09b68168050c/docs/updates.mdx
[v2-preview]: https://github.com/agentclientprotocol/agent-client-protocol/blob/6cfd016aa671d049c7ae35a0354f09b68168050c/docs/announcements/acp-v2-preview.mdx
[docs-json]: https://github.com/agentclientprotocol/agent-client-protocol/blob/6cfd016aa671d049c7ae35a0354f09b68168050c/docs/docs.json
[init]: https://github.com/agentclientprotocol/agent-client-protocol/blob/6cfd016aa671d049c7ae35a0354f09b68168050c/docs/protocol/v1/initialization.mdx
[auth]: https://github.com/agentclientprotocol/agent-client-protocol/blob/6cfd016aa671d049c7ae35a0354f09b68168050c/docs/protocol/v1/authentication.mdx
[setup]: https://github.com/agentclientprotocol/agent-client-protocol/blob/6cfd016aa671d049c7ae35a0354f09b68168050c/docs/protocol/v1/session-setup.mdx
[list]: https://github.com/agentclientprotocol/agent-client-protocol/blob/6cfd016aa671d049c7ae35a0354f09b68168050c/docs/protocol/v1/session-list.mdx
[config]: https://github.com/agentclientprotocol/agent-client-protocol/blob/6cfd016aa671d049c7ae35a0354f09b68168050c/docs/protocol/v1/session-config-options.mdx
[commands]: https://github.com/agentclientprotocol/agent-client-protocol/blob/6cfd016aa671d049c7ae35a0354f09b68168050c/docs/protocol/v1/slash-commands.mdx
[terminals]: https://github.com/agentclientprotocol/agent-client-protocol/blob/6cfd016aa671d049c7ae35a0354f09b68168050c/docs/protocol/v1/terminals.mdx
[toolcalls]: https://github.com/agentclientprotocol/agent-client-protocol/blob/6cfd016aa671d049c7ae35a0354f09b68168050c/docs/protocol/v1/tool-calls.mdx
[ext]: https://github.com/agentclientprotocol/agent-client-protocol/blob/6cfd016aa671d049c7ae35a0354f09b68168050c/docs/protocol/v1/extensibility.mdx
[rfd-auth]: https://github.com/agentclientprotocol/agent-client-protocol/blob/6cfd016aa671d049c7ae35a0354f09b68168050c/docs/rfds/auth-methods.mdx
[rfd-mcp-acp]: https://github.com/agentclientprotocol/agent-client-protocol/blob/6cfd016aa671d049c7ae35a0354f09b68168050c/docs/rfds/mcp-over-acp.mdx
[rfd-options]: https://github.com/agentclientprotocol/agent-client-protocol/blob/6cfd016aa671d049c7ae35a0354f09b68168050c/docs/rfds/session-options.mdx
[rfd-skills]: https://github.com/agentclientprotocol/agent-client-protocol/blob/6cfd016aa671d049c7ae35a0354f09b68168050c/docs/rfds/agent-skills.mdx
[c]: https://github.com/agentclientprotocol/claude-agent-acp/tree/c0afbf7fe8d93a6b4524edda5cfa130e009d5a1f
[c-readme]: https://github.com/agentclientprotocol/claude-agent-acp/blob/c0afbf7fe8d93a6b4524edda5cfa130e009d5a1f/README.md
[c-license]: https://github.com/agentclientprotocol/claude-agent-acp/blob/c0afbf7fe8d93a6b4524edda5cfa130e009d5a1f/LICENSE
[c-cli]: https://github.com/agentclientprotocol/claude-agent-acp/blob/c0afbf7fe8d93a6b4524edda5cfa130e009d5a1f/src/claude-cli.ts
[c-auth]: https://github.com/agentclientprotocol/claude-agent-acp/blob/c0afbf7fe8d93a6b4524edda5cfa130e009d5a1f/src/auth-methods.ts#L5-L83
[c-hide]: https://github.com/agentclientprotocol/claude-agent-acp/blob/c0afbf7fe8d93a6b4524edda5cfa130e009d5a1f/src/hide-claude-auth.ts#L1-L40
[c-init]: https://github.com/agentclientprotocol/claude-agent-acp/blob/c0afbf7fe8d93a6b4524edda5cfa130e009d5a1f/src/v1/acp-agent.ts#L1899-L2030
[c-ask]: https://github.com/agentclientprotocol/claude-agent-acp/blob/c0afbf7fe8d93a6b4524edda5cfa130e009d5a1f/src/v1/acp-agent.ts#L10942-L10953
[c-modes]: https://github.com/agentclientprotocol/claude-agent-acp/blob/c0afbf7fe8d93a6b4524edda5cfa130e009d5a1f/src/session-mode.ts#L565-L610
[c-status]: https://github.com/agentclientprotocol/claude-agent-acp/blob/c0afbf7fe8d93a6b4524edda5cfa130e009d5a1f/src/auth-status-reporter.ts#L294-L313
[c-sp]: https://github.com/agentclientprotocol/claude-agent-acp/blob/c0afbf7fe8d93a6b4524edda5cfa130e009d5a1f/src/client-system-prompt.ts#L24-L26
[x]: https://github.com/agentclientprotocol/codex-acp/tree/56c0e719d02c86999245c9c1a7ebff36a926ad47
[x-readme]: https://github.com/agentclientprotocol/codex-acp/blob/56c0e719d02c86999245c9c1a7ebff36a926ad47/README.md
[x-auth]: https://github.com/agentclientprotocol/codex-acp/blob/56c0e719d02c86999245c9c1a7ebff36a926ad47/docs/authentication.md
[x-init]: https://github.com/agentclientprotocol/codex-acp/blob/56c0e719d02c86999245c9c1a7ebff36a926ad47/src/CodexAcpServer.ts#L983-L1022
[x-modes]: https://github.com/agentclientprotocol/codex-acp/blob/56c0e719d02c86999245c9c1a7ebff36a926ad47/src/AgentMode.ts#L45-L110
[z]: https://github.com/zed-industries/zed/tree/42fb30949a644b13e03fd6bf3fa611c8e98c09e0
[z-doc]: https://github.com/zed-industries/zed/blob/42fb30949a644b13e03fd6bf3fa611c8e98c09e0/docs/src/ai/external-agents.md
[z-reg]: https://github.com/zed-industries/zed/blob/42fb30949a644b13e03fd6bf3fa611c8e98c09e0/crates/project/src/agent_registry_store.rs
[z-srv]: https://github.com/zed-industries/zed/blob/42fb30949a644b13e03fd6bf3fa611c8e98c09e0/crates/project/src/agent_server_store.rs
[z-acp]: https://github.com/zed-industries/zed/blob/42fb30949a644b13e03fd6bf3fa611c8e98c09e0/crates/agent_servers/src/acp.rs#L137-L180
[z-v1]: https://github.com/zed-industries/zed/blob/42fb30949a644b13e03fd6bf3fa611c8e98c09e0/crates/agent_servers/src/acp/v1.rs#L521-L555
[z-auth]: https://github.com/zed-industries/zed/blob/42fb30949a644b13e03fd6bf3fa611c8e98c09e0/crates/acp_thread/src/auth_methods.rs#L1-L40
[z-blog]: https://zed.dev/blog/acp-registry
[jb-doc]: https://www.jetbrains.com/help/ai-assistant/acp.html
[prev]: https://github.com/Broco98/atelier/blob/research/agent-config-loading/docs/research/agent-config-loading.md

---

## 요약

1. **ACP Registry는 ACP 프로젝트가 운영하는 「설치할 수 있는 Runtime 목록」이다.** `agentclientprotocol/registry` 저장소의 `<id>/agent.json`을 CI가 검사해 `registry.json` 하나로 묶고 CDN에 올린다. RFD가 Completed로 넘어가 2026-03-09에 stable이 됐다. 저장소는 Apache-2.0이고, 각 Runtime은 제 라이선스를 따른다. ACP의 lead maintainer는 Zed(Ben Brandt)와 JetBrains(Sergey Ignatov)다. #665가 말한 「ACP store or registry」에 해당하는 것은 이것이다. 「store」라는 이름의 것은 따로 찾지 못했다.
2. **클라이언트는 JSON 파일 하나를 받는다.** `https://cdn.agentclientprotocol.com/registry/v1/latest/registry.json`(캐시 5분)이다. publish할 때마다 `…/registry/v1/v<YYYY.MM.DD>-<커밋>/registry.json`도 immutable로 올라간다. 형식 판은 `"version": "1.0.0"`이다. JetBrains용 view가 셋 따로 있다.
3. **항목은 「어떻게 받아서 띄우나」만 적는다.** `distribution`은 `binary`(플랫폼별 archive · `cmd` · `args` · `env` · 선택 `sha256`), `npx`(`package` · `args` · `env`), `uvx` 가운데 하나 이상이다. 판은 고정해야 하고 `latest`는 거절된다. **기능(capability)과 로그인 방법은 manifest에 없다.** 2026-02-04 RFD 개정에서 뺐다. 그것은 Runtime을 띄운 뒤 ACP `initialize`가 알린다.
4. **판은 매시간 자동으로 오른다.** registry CI가 npm · PyPI · GitHub Releases를 보고 `main`에 바로 커밋한다. 그래서 `latest`를 따르는 클라이언트는 Runtime 판이 시간 단위로 바뀐다.
5. **로그인을 지원해야 등재된다.** `initialize`의 `authMethods`에 type `agent` 또는 `terminal`이 하나 이상 있어야 하고, CI가 실제로 띄워서 확인한다. `agent`는 client가 `authenticate`를 부르면 Runtime이 브라우저 OAuth를 스스로 한다. `terminal`은 client가 같은 Runtime 명령에 `args` · `env`를 붙여 대화형 터미널로 띄우고, 끝나면 다시 이어 `initialize`한다.
6. **지금 `registry.json`에 47개가 있다.** 저장소의 manifest 47개 가운데 기본 view에서 빠지는 `github-copilot`을 뺀 46개와, 호환 항목 `opencode-v2`다. Claude는 `claude-acp`(`claude-agent-acp` 0.117.1, binary + npx), Codex는 `codex-acp`(2.14.1, npx만), Gemini CLI는 `gemini`(`npx @google/gemini-cli@0.73.0 --acp`)다. 그 밖에 GitHub Copilot CLI, Cursor, OpenCode, goose, Junie, Kiro, Devin, Qwen Code 등이 있다. macOS arm64에서 띄울 길은 47개 모두 있다: binary만 22, npx만 20, 둘 다 3, uvx만 2(둘 다 quarantine).
7. **Claude adapter와 Codex adapter는 제 엔진을 함께 가져온다.** `claude-agent-acp`는 Claude CLI(`claude`)를 함께 배포한다. `CLAUDE_CODE_EXECUTABLE`로 바꿀 수 있고, 그 CLI는 2.1.328 이상이어야 한다. `codex-acp`는 npm 의존성 `@openai/codex` ^0.177.3을 쓰고 `CODEX_PATH`로 바꾼다. 로그인 방법은 Claude가 `terminal`뿐이고(`--cli auth login --claudeai` · `--console`), Codex는 `agent`다(`chat-gpt`, `api-key`, 조건부로 `chat-gpt-device-code` · `gateway`).
8. **Zed와 JetBrains는 registry를 설치 목록으로 쓴다.**
   - Zed는 한 시간 간격으로 받아 디스크에 캐시한다. 현재 플랫폼의 binary가 있으면 npx보다 먼저 고른다. npx는 Zed가 관리하는 Node로 Runtime마다 폴더에 `npm install`한다. 새 판이 보이면 알린다. uvx를 다루는 코드는 찾지 못했다.
   - JetBrains는 필요한 Node · Python runtime을 받아 관리한다. 새 판은 파란 점으로 보이고, 사람이 Update를 누른다.
   - 둘 다 registry 밖 Runtime을 위한 custom 설정(`agent_servers`)을 따로 둔다.
9. **ACP가 모든 Runtime에 보장하는 바닥은 좁다.** `initialize`, `session/new`, `session/prompt`, `session/cancel`, `session/update`, 프롬프트의 `text` · `resource_link` 블록, stdio MCP 서버가 전부다. `session/load` · `resume` · `list` · `close` · `delete`, `additionalDirectories`, `systemPrompt`, `logout`, `auth/status`, HTTP MCP, 이미지 프롬프트는 모두 `initialize`의 capability로 알리는 선택 기능이다. 알리지 않은 것은 부르면 안 된다(MUST NOT).
10. **Runtime마다 다른 것이 많다.** ACP는 다음을 정하지 않는다: 설정 파일(지시문 · skill · MCP)을 어디서 싣나, 추가 폴더가 쓰기를 여나, 읽기 전용을 어떻게 강제하나, 어떤 mode가 있나, 어떤 도구 호출이 permission을 묻나. mode 예를 들면 Claude는 `default` `acceptEdits` `plan` `auto` `bypassPermissions`, Codex는 `read-only` `workspace-write` `agent` `agent-full-access` 등이다. 명세는 root set이 셸 명령을 막는 것은 「sandbox가 강제할 때만」이라고 적는다. Claude Code · Codex의 설정 로딩은 [앞 조사][prev]에 있다.
11. **v1의 Codex 찾기(`discovery.rs`)는 「사용자가 PATH에 미리 깐 프로그램」을 전제로 한다.** registry로 띄우면 codex-acp는 판이 고정된 npx 패키지가 되고, `codex`는 그 패키지의 의존성이 되며, 판은 registry가 정한다. v1이 시험한 판(codex-acp 2.2.2 · codex 0.162.1)과 지금 registry의 판(2.14.1 · ^0.177.3)은 이미 멀다.
12. **v1 Claude 변환기(`translator`)가 하는 일의 대부분을 `claude-agent-acp`도 한다.** 띄우기, permission을 `session/request_permission`으로 옮기기, mode · model, resume · load, MCP 넘기기가 그렇다. 다른 점도 있다.
    - 변환기는 `authMethods: []`이고 로그인은 앱이 따로 했다. adapter는 `auth.terminal`을 알린 client에게만 로그인 방법을 낸다.
    - adapter는 `auth/status`로 계정(email · 조직)을 보낸다.
    - adapter는 client가 `elicitation.form`을 알리지 않으면 `AskUserQuestion` 도구를 끈다. v1은 elicitation을 알리지 않았다.
    - 변환기가 내던 Atelier 전용 `_meta.atelier.*`(`discardMessage`, `outOfTurn`)는 adapter에 없다.

---

## 1. Registry란

### 1.1 주인 · 상태 · 라이선스

- **저장소.** GitHub org `agentclientprotocol`의 `registry`다(2025-12-17 생성, API 조회). README는 사람이 보는 페이지로 `https://agentclientprotocol.com/registry`를 가리킨다([README L5][reg-readme]). 그 페이지의 원본은 명세 저장소의 [`docs/get-started/registry.mdx`][doc-registry]다. 「The ACP Registry is an easy way for developers to distribute their ACP-compatible agents to any client that speaks the protocol」라고 적는다.
- **설계.** ACP RFD 「ACP Agent Registry」다. 저자는 @ignatov, champion은 @benbrandt다([RFD L5-6][rfd-registry]).
  - 2025-11-28 초안.
  - 2026-02-04 개정에서 `schema_version`, `homepage`, `capabilities`, `auth`를 빼고 `distribution`을 `binary` · `npx` · `uvx`로 나눴다([RFD L205-209][rfd-registry]).
  - 2026-03-09 Completed. 「the initial version of the registry is stabilized」([announcement][ann-registry], [updates.mdx][updates] 「ACP Registry is Released」).
- **누가.** 명세 저장소의 lead maintainer는 Ben Brandt(zed.dev)와 Sergey Ignatov(jetbrains.com)다([MAINTAINERS.md L7-12][maintainers]). Zed blog는 JetBrains가 「registry specification을 밀었다」고 적고, 「Zed and JetBrains IDEs now have built-in registry support」라고 한다([Zed blog][z-blog]).
- **라이선스.** 저장소는 Apache-2.0이다. 「Individual agents are subject to their own licenses」([README L47-49][reg-readme]).
  - 각 항목은 `license`(SPDX 또는 `"proprietary"`)와 `license_url`을 가진다. `license_url`은 필수이고 `dimcode`만 예외다([agent.schema.json][reg-schema]).
  - 47개 가운데 18개가 `proprietary`(대소문자 섞임)다.
- **이용 조건.** CDN 이용 약관이나 호출 제한은 찾지 못했다. 응답 헤더는 `access-control-allow-origin: *`이고 Cloudflare가 낸다.
- **「curated」.** 등재는 PR로 하고 CI를 통과해야 한다. README는 「This registry maintains a curated list of **agents that support user authentication**」라고 적는다([README L9-13][reg-readme]).

### 1.2 클라이언트가 받는 법

| URL (`https://cdn.agentclientprotocol.com/registry/v1/…`) | 내용 |
| --- | --- |
| `latest/registry.json` | 기본 view. `github-copilot`(Copilot language server 판)은 빠진다. `preview` 키는 지운다 |
| `latest/registry-for-jetbrains.json` | JetBrains view. `github-copilot-cli`가 빠진다. `claude-acp`는 npx만 남기고 `--hide-claude-auth`를 붙이며 `bundled: true`를 단다. 최상위에 `environments.node`(Node 24.22.1과 플랫폼별 sha256)가 있다 |
| `latest/registry-for-jetbrains-preview.json` | JetBrains view에서 preview 채널 판으로 갈아 끼운 것. preview는 검증하지 않는다 |
| `latest/registry-for-jetbrains-air.json` | JetBrains Air용. `gemini`가 빠진다 |
| `v<YYYY.MM.DD>-<짧은 커밋>/…` | publish마다 남는 snapshot. `Cache-Control: public, max-age=31536000, immutable` |
| `latest/<id>.svg` | 아이콘. 16×16, `currentColor` 단색 |

출처: [README L15-33][reg-readme], [`build_registry.py` L831-921][reg-build], [`build-registry.yml` L119-172][reg-build-yml]. snapshot URL `…/v1/v2026.12.13-0045f54/registry.json`이 200으로 오는 것을 확인했다.

- **캐시.** `latest`는 `public, max-age=300`으로 올라간다. 받은 응답에도 `etag`와 `last-modified`가 있었다.
- **최상위 모양.** 실제 파일은 `{"version": "1.0.0", "agents": [...], "extensions": []}`다.
  - `extensions`는 `build_registry.py`가 쓴다(L910). 그런데 [`registry.schema.json`][reg-rschema]은 `additionalProperties: false`로 `version` · `agents`만 허용한다. `extensions`의 쓰임새는 문서에서 찾지 못했다.
  - `version`의 설명은 「Registry schema version」이다. URL의 `v1`은 업로드 prefix(`S3_PREFIX: registry/v1`)다. 이 둘이 어떻게 함께 바뀌는지 적은 곳은 찾지 못했다.
- **갱신 경로.** `main`에 push하면 build → 인증 검사 → R2(S3 호환)로 snapshot과 `latest`를 올린다 → GitHub release를 만든다(release 이름 예: `Registry v2026.12.13-0045f54`).

### 1.3 항목 형식

필수 필드는 `id`(`^[a-z][a-z0-9-]*$`, 폴더 이름과 같음), `name`, `version`(`X.Y.Z`), `description`, `distribution`, `license_url`이다. 선택 필드는 `repository`, `website`, `authors`, `license`, `icon`(build가 채움)이다([agent.schema.json][reg-schema], [CONTRIBUTING L129-149][reg-contrib]).

| `distribution` | 필드 | 띄우는 법 ([FORMAT.md L120-130][reg-format]) |
| --- | --- | --- |
| `binary` | 플랫폼 키 → `{archive, cmd, args?, env?, sha256?}` | 받아서 풀고 `cmd`를 띄운다. `.zip` · `.tar.gz` · `.tgz` · `.tar.bz2` · `.tbz2` 또는 raw binary. `.dmg` · `.pkg` 같은 설치 형식은 거절된다 |
| `npx` | `package`(판 포함), `args?`, `env?` | `npx <package> [args]` |
| `uvx` | `package`, `args?`, `env?` | `uvx <package> [args]` |

- **플랫폼 키.** `darwin-aarch64`, `darwin-x86_64`, `linux-aarch64`, `linux-aarch64-musl`, `linux-x86_64`, `linux-x86_64-musl`, `windows-aarch64`, `windows-x86_64`다. musl 호스트에서는 `-musl` 키만 쓰고, 없으면 binary를 못 쓰는 것으로 친다(SHOULD)([FORMAT.md L138-167][reg-format]).
- **`sha256`은 선택이다.** CONTRIBUTING은 「should pin」이라고 적는다. 2026-12-13 기준 `darwin-aarch64` binary 가운데 `sha256`이 없는 것이 7개다(`cortex-code`, `corust-agent`, `cursor`, `devin`, `junie`, `stakpak`, `vtcode`).
- **판.** 배포 판은 항목의 `version`과 같아야 하고, binary URL의 `/latest/`와 패키지의 `@latest`는 거절된다([CONTRIBUTING L214-225][reg-contrib]).
- **preview 채널.** `agent.json`의 선택 `preview` 블록(`version` · `distribution`)이다. 공개 `registry.json`에서는 지워지고, `registry-for-jetbrains-preview.json`에만 반영된다([FORMAT.md L50-118][reg-format]).
- **RFD와 지금 저장소가 다른 곳.** 아래에서는 저장소 문서를 기준으로 읽었다.
  - RFD는 binary를 내면 세 OS 모두 「must」이고 CI가 거절한다고 적는다([RFD L57][rfd-registry]). 지금 CONTRIBUTING은 빠진 OS를 경고만 한다(L101, L209-212). 실제로 `claude-acp`의 binary에는 Windows 키가 없다.
  - RFD 예시는 `releases/latest/download/…`와 `pyagent@latest`를 쓰는데, 지금 CI는 `latest`를 거절한다.
- **명세가 정하지 않는 것.** 클라이언트마다 다르다(§3).
  - npx · uvx를 어떤 Node · uv로 돌리나, 어느 폴더에 까나, npx에 `--yes`를 주나.
  - binary를 어디에 푸나, `cmd`가 archive 안 어디에 있나.
  - registry CI는 이렇게 한다([`verify_agents.py` L486-608][reg-verify]): npx는 `npx --prefix <sandbox> --yes <package> <args>`로 띄운다. binary는 푼 폴더에서 `cmd` 이름을 찾아 실행 권한을 주고 그 폴더를 cwd로 띄운다.

### 1.4 판과 갱신

- **자동 판 올림.** `.github/workflows/update-versions.yml`이 매시간 17분(`17 * * * *`)에 돈다. npm 최신, PyPI 최신, GitHub Releases 최신을 보고 `main`에 바로 커밋한다. `repository`가 GitHub가 아니면 사람이 PR로 올린다([AGENTS.md L155-183][reg-agents], [CONTRIBUTING L151-159][reg-contrib]).
  - stable 판을 올릴 때만 로그인 검사를 다시 한다. 실패한 Runtime만 그 판 올림에서 빠지고 나머지는 커밋된다.
- **quarantine.** [`quarantine.json`][reg-quarantine]에 5개가 있다: `agoragentic-acp`(postinstall 스크립트), `deepagents`(npm 의존성 누락), `fast-agent`(wheel에 모듈 없음), `minion-code`(Python 의존성), `vtcode`(Windows build 없음).
  - 자동 판 올림에서 빠진다(`update_versions.py` L166-192).
  - protocol matrix에도 없다. matrix의 43개 가운데 이 5개는 0개다.
  - `registry.json`에는 그대로 실려 있다.
- **호환 id.** `COMPATIBILITY_IDS = {"opencode-v2": "opencode"}`다([`registry_utils.py` L15][reg-utils]). 같은 내용으로 이름 끝에 「(legacy ID)」가 붙은 항목을 만든다.
- **matrix.** 매일 도는 protocol matrix가 Runtime마다 `initialize`와 몇몇 메서드를 찔러 본 결과를 남긴다([latest.md][reg-matrix]). 이 문서의 「matrix」는 2026-12-12 실행분이다. 몇 Runtime은 matrix가 하루 앞선 판을 쟀다(예: `dirac` 0.6.6, registry는 0.6.7).

### 1.5 로그인은 어떻게 선언되고 처리되나

- **manifest에는 로그인 정보가 없다.** 2026-02-04 RFD 개정에서 `auth`를 뺐다. auth-methods RFD는 「Authentication setup could also be included in an Agent's registry declaration, making it static rather than negotiated」를 검토한 대안으로만 적는다([auth-methods RFD L178-181][rfd-auth]). 로그인은 `initialize`에서 협상한다.
- **등재 조건.** `initialize` 응답의 `authMethods`에 type `agent` 또는 `terminal`이 하나 이상 있어야 한다([AUTHENTICATION.md L5-9][reg-auth], [CONTRIBUTING L246-268][reg-contrib]).
  - CI의 시험 client는 `clientCapabilities`로 `terminal: true`, `fs`, `_meta: {"terminal_output": true, "terminal-auth": true}`를 보낸다([`client.py` L236-255][reg-client-init]). 표준 `auth.terminal`이 아니라 옛 확장 표식 `_meta["terminal-auth"]`다.
  - 방법에 `type`이 없으면 `_meta`의 `terminal-auth` / `agent-auth`를 보고, 그것도 없으면 `agent`로 친다([`client.py` L63-112][reg-client]).
- **ACP v1 명세(stable)의 로그인.** 출처: [authentication.mdx][auth].
  - `agent`(기본 type, `type`이 없으면 이것): client가 `authenticate { methodId }`를 부르고, 성공하면 `{}`가 온다(L79-91, L135-168). registry 문서는 「agent가 로컬 HTTP 서버를 띄우고 기본 브라우저로 OAuth를 연다」고 설명한다([AUTHENTICATION.md L16-43][reg-auth]).
  - `terminal`(2026-08-20 stable): client가 `clientCapabilities.auth.terminal: true`를 알려야 Runtime이 낼 수 있다([initialization.mdx L121-127][init]).
    - client는 「ACP 연결과 같은 Runtime 프로그램과 기본 launch 설정」에 `args`를 붙이고 `env`를 덮어 대화형 터미널로 띄운다. exit 0이면 성공이다. 그 뒤 다시 이어 `initialize`한다.
    - descriptor는 명령을 줄 수 없다. 명령은 client가 제 설정에서 정한다. terminal 방법으로 `authenticate`를 부르면 안 된다(MUST NOT).
    - launch safety(SHOULD): `args`는 셸 한 줄로 만들지 말고 따로 넘긴다. `PATH`, `DYLD_*`, `NODE_OPTIONS`, `HTTPS_PROXY` 같은 env는 사람 승인 없이 쓰지 않는다. 띄우기 전에 `args` · `env`를 보여 준다(L170-195).
  - `logout`: `agentCapabilities.auth.logout`이 있을 때만 부른다(L197-233).
  - `auth/status` · `auth/status_update`(2026-12-07 stable): `agentCapabilities.auth.status`가 있을 때만 쓴다(L235-438).
    - `state`는 `authenticated` · `unauthenticated` · `not_required` · `unknown`이다. `unknown`이면 `session/new`를 해 보고 `-32000`을 처리해도 된다.
    - `accounts`(label, email, organization …)는 표시용이다. client는 name · email · organization을 로그나 telemetry로 보내지 않는다(SHOULD NOT, L409-416).
  - 로그인이 필요하다는 오류는 `-32000`(Authentication required)이다. `session/new`가 낼 수 있다([session-setup.mdx L10][setup]).
- **`env_var` type은 없어졌다.** 2026-07-27에 남은 unstable `env_var` 타입을 지웠고, SDK는 옛 descriptor를 `agent`로 읽는다([auth-methods RFD L171-176, L194-195][rfd-auth]).
  - registry의 [AUTHENTICATION.md L7][reg-auth]는 아직 「ACP specification defines additional authentication methods (such as Environment Variable Auth)」라고 적는다. 옛 글이다.
  - matrix에는 `env_var`를 내는 Runtime이 아직 있다(`dirac`, `glm-acp-agent`, `minimax-code`).
- **matrix 수치(2026-12-12).** 43개 가운데 `initialize` 성공 42개. 로그인 안 된 CI에서 `session/new`가 `auth_required`인 것 27개.

---

## 2. 지금 들어 있는 Runtime

### 2.1 Claude · Codex · Gemini

| id | 판 | 배포 | macOS arm64에서 띄우는 명령 | 로그인 type (matrix) | session 기능 (matrix) |
| --- | --- | --- | --- | --- | --- |
| [`claude-acp`][reg-claude] | 0.117.1 | binary(macOS arm64 · x64, Linux glibc · musl, Windows 없음) + npx | `claude-agent-acp-darwin-arm64.zip`을 풀고 `./claude-agent-acp`, 또는 `npx @agentclientprotocol/claude-agent-acp@0.117.1` | `terminal` | load, list, fork, resume |
| [`codex-acp`][reg-codex] | 2.14.1 | npx | `npx @agentclientprotocol/codex-acp@2.14.1` | `agent` | load, list, fork, resume |
| [`gemini`][reg-gemini] | 0.73.0 | npx | `npx @google/gemini-cli@0.73.0 --acp` | `agent` | load |

matrix는 `loadSession`과 `session/list` · `fork` · `resume` · `stop` · `set_model`만 본다. `additionalDirectories`, `systemPrompt`, MCP transport, `auth.status`는 보지 않는다.

**`claude-acp` (= `claude-agent-acp`)**

- **누가 · 라이선스.** 저자 표기는 Anthropic, Zed Industries, JetBrains다. registry의 `license`는 `"proprietary"`인데 저장소의 [LICENSE][c-license]는 Apache-2.0(Copyright Zed Industries)이다. 이 차이의 까닭은 적힌 곳을 찾지 못했다.
- **어떤 Claude가 도나.** Claude Agent SDK 0.3.341 위에서 Claude CLI를 띄운다. 쓰는 CLI는 이 순서로 정한다([`claude-cli.ts` L20-33, L117-150][c-cli]).
  1. `CLAUDE_CODE_EXECUTABLE`.
  2. standalone executable이면 옆에 함께 온 `claude`. release archive에는 「`claude-agent-acp`, and the Claude CLI (`claude`) it runs」 두 파일이 들어 있고 Node가 필요 없다([README L41-55][c-readme]).
  3. SDK의 플랫폼 패키지(`@anthropic-ai/claude-agent-sdk-darwin-arm64/claude`). npm 판은 Node 22 이상이 필요하다(`engines`).
  - 그러니 registry로 깔면 **사용자가 깐 `claude`가 아니라 adapter가 가져온 Claude CLI가 돈다.** 사용자의 것을 쓰려면 `CLAUDE_CODE_EXECUTABLE`을 주고, 그 판은 Claude Code 2.1.328 이상이어야 한다.
- **로그인 방법.** 출처: [`auth-methods.ts`][c-auth], [`v1/acp-agent.ts` initialize][c-init].
  - client가 `auth.terminal: true` 또는 `_meta["terminal-auth"]: true`를 알릴 때만 `authMethods`가 채워진다. 둘 다 없으면 빈 배열이다(client가 `auth._meta.gateway`를 알리면 gateway 방법 둘만 붙는다).
  - 방법은 `claude-ai-login`(`args: ["--cli", "auth", "login", "--claudeai"]`)과 `console-login`(`--cli auth login --console`)이다. 원격(SSH, `NO_BROWSER`, `CLAUDE_CODE_REMOTE`)이면 구독 로그인이 `claude-login`(`--cli`, 곧 `claude /login` TUI)으로 바뀐다. `--cli`는 adapter가 Claude CLI처럼 도는 모드다.
  - type `agent` 방법은 없다. 그래서 `authenticate`로 Claude 로그인을 하는 길은 없다(gateway 제외).
- **로그인 상태.** `auth.status`를 알린다. adapter가 `<쓰는 CLI> auth status --json`을 돌려 정한다([`auth-status-reporter.ts` L294-313][c-status]). v1이 하던 것과 같은 명령이지만, adapter가 고른 CLI로 돈다.
- **JetBrains view만의 차이.** npx만 남기고 `--hide-claude-auth`를 붙인다. 그러면 claude.ai 구독 로그인 방법을 숨기고, Free · Pro · Max · Team 구독으로 과금될 세션과 턴을 `authRequired`로 거절한다. Enterprise 플랜은 예외다([`hide-claude-auth.ts`][c-hide], [`build_registry.py` L844-859][reg-build]).
- **알리는 capability(v1).** 출처: [initialize][c-init].
  - `loadSession`.
  - `sessionCapabilities`: `additionalDirectories`, `close`, `delete`, `fork`, `list`, `options`, `resume`, `status`, `systemPrompt`(`append`와 `override`, [`client-system-prompt.ts`][c-sp]), `title`.
  - `promptCapabilities`: `image`, `embeddedContext`.
  - `mcpCapabilities`: `http`, `sse`, `acp`.
  - `auth`: `logout`, `status`.
  - 비표준 `quota`, `providers`.
- **ACP v2도 함께 낸다.** `CLAUDE_AGENT_ACP_PROTOCOL`(`auto` · `v1` · `v2`)로 제한할 수 있다([README L62-73][c-readme]).

**`codex-acp`**

- **누가 · 라이선스.** 저자 표기는 OpenAI, JetBrains, Zed다. Apache-2.0이다. registry에는 npx만 있다. 저장소는 `npm run bundle:all`로 binary를 만들 수 있다고 적지만 registry에는 올라 있지 않다.
- **엔진.** Codex App Server를 띄우고 ACP와 Codex 사이를 옮긴다. npm 패키지가 `@openai/codex` ^0.177.3을 품고, `CODEX_PATH`로 다른 `codex`를 쓴다([README L34-63][x-readme]).
- **로그인(type `agent`).** 출처: [docs/authentication.md][x-auth].
  - `api-key`: 항상 낸다. `_meta["api-key"].apiKey`, 없으면 `CODEX_API_KEY`, 그다음 `OPENAI_API_KEY`를 쓴다.
  - `chat-gpt`: `NO_BROWSER`가 없을 때 낸다. 로컬 브라우저를 연다.
  - `chat-gpt-device-code`: client가 URL elicitation을 알릴 때 낸다.
  - `gateway`: client가 `auth._meta.gateway`를 알릴 때 낸다.
  - 이미 ChatGPT 로그인이 살아 있으면 바로 성공한다. `logout`과 `auth/status`도 있다.
- **알리는 capability(v1).** 출처: [`CodexAcpServer.ts` L983-1022][x-init].
  - `loadSession`.
  - `sessionCapabilities`: `resume`, `list`, `close`, `delete`, `fork`, `options`(설정이 켜져 있을 때), `title`, `additionalDirectories`, `systemPrompt`(`append`만).
  - `promptCapabilities`: `embeddedContext`, `image`.
  - `mcpCapabilities`: `http`, `acp`(조건부). `sse`는 `false`다.
  - `auth`: `logout`, `status`.
- **프로세스 env.** `CODEX_CONFIG`, `MODEL_PROVIDER`, `DEFAULT_AUTH_REQUEST`, `INITIAL_AGENT_MODE`, `NO_BROWSER`, `APP_SERVER_LOGS`([README L79-90][x-readme]).

**`gemini`**

- Google 것이고 Apache-2.0이다. `npx @google/gemini-cli@0.73.0 --acp`로 띄운다. 소스는 읽지 않았다.
- matrix로는 로그인이 `agent`이고, capability는 `loadSession`뿐이다(`list` · `resume` 없음). 로그인 안 된 CI에서 `session/new`가 `-32000`이었다.
- JetBrains Air view에서 빠진다(「Gemini CLI is not supported in JetBrains Air」, `build_registry.py` L838-839).
- Zed 문서: `GEMINI_API_KEY` · `GOOGLE_AI_API_KEY`가 있으면 그것을 쓴다. 없으면 Zed의 Google AI 키를 `GEMINI_API_KEY`로 넘긴다([external-agents.md L61-67][z-doc]).

### 2.2 전체 목록

2026-12-13 `registry.json`의 47개다. 「args」는 npx · uvx면 그 `args`, binary만 있으면 `darwin-aarch64`의 `args`다. 「로그인」과 「session 기능」은 2026-12-12 matrix 값이다(load = `loadSession`, list · fork · resume = `session/*`).

| id | 이름 | 판 | 배포 | args | license | 로그인 | session 기능 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `agoragentic-acp` | Agoragentic | 1.3.0 | npx | `--acp` | MIT | (matrix 없음) | - |
| `amp-acp` | Amp | 0.13.0 | binary | - | Apache-2.0 | terminal | load list resume |
| `antigravity-acp` | Google Antigravity | 1.5.29 | binary | `acp --process-per-session` | proprietary | agent | load list fork resume |
| `auggie` | Auggie CLI | 0.37.0 | npx | `--acp` | proprietary | terminal | load list |
| `autohand` | Autohand Code | 0.9.14 | binary | `--acp` | Apache-2.0 | terminal | load list fork resume set_model |
| `bob` | Bob | 2.1.0 | npx | `acp` | proprietary | agent | load list resume |
| `claude-acp` | Claude Agent | 0.117.1 | binary + npx | - | proprietary | terminal | load list fork resume |
| `cline` | Cline | 3.0.76 | npx | `--acp` | Apache-2.0 | agent | load |
| `codebuddy-code` | Codebuddy Code | 2.191.0 | npx | `--acp` | Proprietary | agent | load |
| `codex-acp` | Codex | 2.14.1 | npx | - | Apache-2.0 | agent | load list fork resume |
| `cortex-code` | Cortex Code | 1.0.73 | binary | `acp serve` | proprietary | (initialize 실패) | - |
| `corust-agent` | Corust Agent | 0.6.0 | binary | - | GPL-3.0-or-later | agent | - |
| `crow-cli` | crow-cli | 0.1.52 | binary | `acp` | MIT | terminal | load list fork |
| `cursor` | Cursor | 2026.12.10 | binary | `acp` | proprietary | agent | load list |
| `deepagents` | DeepAgents | 0.1.7 | npx | - | MIT | (matrix 없음) | - |
| `devin` | Devin | 3000.17.16 | binary | `acp` | proprietary | agent, terminal | load list |
| `dimcode` | DimCode | 0.5.38 | npx | `acp` | proprietary | terminal | load list fork resume |
| `dirac` | Dirac | 0.6.7 | npx | `--acp` | Apache-2.0 | agent, env_var, terminal | load list fork resume |
| `factory-droid` | Factory Droid | 1.33.0 | npx | `exec --output-format acp-daemon` | proprietary | agent | load list fork resume |
| `fast-agent` | fast-agent | 0.10.66 | uvx | `-x` | Apache 2.0 | (matrix 없음) | - |
| `gemini` | Gemini CLI | 0.73.0 | npx | `--acp` | Apache-2.0 | agent | load |
| `github-copilot-cli` | GitHub Copilot | 1.0.125 | npx | `--acp` | proprietary | terminal | load list |
| `gitlab-duo` | GitLab Duo | 10.9.0 | binary | `acp` | MIT | agent | load list resume |
| `glm-acp-agent` | GLM Agent | 1.21.0 | npx | - | Apache-2.0 | agent, env_var | load list fork resume set_model |
| `goose` | goose | 1.63.0 | binary | `acp` | Apache-2.0 | agent | load list |
| `grok-build` | Grok Build | 1.0.112 | npx | `agent stdio` | proprietary | agent | load list resume |
| `harn` | Harn | 0.10.204 | binary | `serve acp` | Apache-2.0 | agent | load list resume |
| `junie` | Junie | 4289.3.0 | binary | `--acp=true` | proprietary | agent, terminal | load list fork resume |
| `kilo` | Kilo | 7.8.32 | binary + npx | `acp` | MIT | terminal | load list fork resume |
| `kimchi` | Kimchi | 1.59.0 | binary | `--mode acp` | Apache-2.0 | agent | load list fork resume |
| `kimi` | Kimi CLI (Legacy) | 1.52.0 | binary | `acp` | MIT | terminal | load list resume |
| `kimi-code` | Kimi Code | 2.10.0 | npx | `acp` | MIT | terminal | load list fork resume |
| `kiro` | Kiro CLI | 3.10.2 | binary | `acp` | proprietary | terminal | - |
| `minimax-code` | MiniMax Code | 0.8.8 | npx | `acp` | MIT | env_var, terminal | load list fork resume |
| `minion-code` | Minion Code | 0.1.44 | uvx | `acp` | AGPL-3.0 | (matrix 없음) | - |
| `mistral-vibe` | Mistral Vibe | 3.2.1 | binary | - | Apache-2.0 | agent, terminal | load list fork |
| `muse-code` | Muse Code | 1.4.28 | binary | `acp` | proprietary | agent | load list resume |
| `nova` | Nova | 1.1.70 | npx | `acp` | proprietary | terminal | load list fork resume |
| `opencode` | OpenCode | 2.5.1 | binary | `acp` | MIT | terminal | load list fork resume |
| `opencode-v2` | OpenCode (legacy ID) | 2.5.1 | binary | `acp` | MIT | terminal | load list fork resume |
| `pi-acp` | pi ACP | 0.0.36 | npx | - | MIT | terminal | load list |
| `poolside` | Poolside | 1.0.16 | binary | `acp` | proprietary | terminal | load list |
| `qoder` | Qoder CLI | 1.1.111 | npx | `--acp` | proprietary | terminal | load list fork resume |
| `qwen-code` | Qwen Code | 0.29.10 | npx | `--acp --experimental-skills` | Apache-2.0 | agent | load list resume |
| `sigit` | siGit Code | 1.7.12 | binary + npx | - | Apache-2.0 | agent | load list fork resume |
| `stakpak` | Stakpak | 0.3.88 | binary | `acp` | Apache-2.0 | agent | load |
| `vtcode` | VT Code | 0.96.14 | binary | `acp` | MIT | (matrix 없음) | - |

- 「(matrix 없음)」 다섯은 모두 quarantine에 든 것이다.
- 배포 방식은 Runtime마다 다르다. 많은 CLI가 제 이름 그대로 `--acp` 또는 `acp` 하위 명령으로 ACP를 말한다. Claude · Codex처럼 따로 만든 adapter 패키지도 있다(`claude-agent-acp`, `codex-acp`, `amp-acp`, `pi-acp`).

---

## 3. 다른 클라이언트가 쓰는 법

### 3.1 Zed

- **받기.** `REGISTRY_URL`은 `…/v1/latest/registry.json`이다. 한 시간 throttle(`REFRESH_THROTTLE_DURATION`)로 다시 받는다. fetch 한도는 30초다. 받은 원문과 아이콘을 디스크 캐시에 두고, 시작할 때 캐시부터 읽는다([`agent_registry_store.rs` L20-25, L134-339][z-reg]).
- **고르기.** 호스트의 플랫폼 키를 고른다. Linux musl이면 `-musl` 키를 먼저 본다(L587-612). binary와 npx가 다 있으면 현재 플랫폼의 binary가 있을 때 binary, 아니면 npx다(L438-456). `uvx`는 Zed의 `agent_registry_store.rs` · `agent_server_store.rs`에서 찾지 못했다. Zed가 uvx 항목을 띄우지 않는 것으로 보이지만, 다른 파일까지 확인하지는 않았다.
- **설치.** 출처: [`agent_server_store.rs` L1501-1545, L1680-1730][z-srv].
  - npx는 Zed가 관리하는 Node(`node_runtime::Npm`)로 `<external_agents_dir>/registry/npx/<id>`에 `npm install`한다. 같은 폴더의 동시 설치를 잠금으로 막는다.
  - binary는 판마다 폴더(`versioned_archive_cache_dir`)에 받아 푼다. `sha256`이 없으면 GitHub release asset의 digest를 찾아 쓴다. 쓰는 중인 판은 lease 파일로 지우지 못하게 한다.
- **판 올리기.** registry를 다시 받아 판이 바뀌면 `new_version_available`을 보내고, 그 Runtime을 새 판으로 다시 잇는 길을 둔다(L392-525). 사람이 판을 고정하는 설정은 찾지 못했다.
- **설정.** registry로 깐 Runtime은 settings `agent_servers.<id>`에 registry 항목으로 남는다(`env` 등 per-agent 설정). registry 밖 Runtime은 `"type": "custom"`, `command` · `args` · `env`로 둔다. extension으로 주던 Runtime은 deprecated이고 registry 것으로 자동 이전된다. 둘 다 깔려 있으면 registry가 이긴다([external-agents.md L16-28, L167-192][z-doc], [Zed blog][z-blog]).
- **client가 알리는 capability(v1).** 출처: [`acp/v1.rs` L521-555][z-v1].
  - `fs.readTextFile` · `writeTextFile`, `terminal`.
  - `auth.terminal`과 옛 표식 `_meta["terminal-auth"]`, 그리고 `_meta.terminal_output`.
  - `elicitation.form` · `url`, `subagents`, `plan`.
  - `session.configOptions.boolean`, `session.compaction`, `session.notices`.
- **프로토콜 판.** v2는 `AcpBetaFeatureFlag`가 켜졌을 때만 먼저 시도하고, 기본은 v1이다([`acp.rs` L137-180][z-acp]).
- **로그인 UX.** Runtime마다 다르다고 적는다. Claude Agent 스레드에서는 `/login`을 친다. Poolside는 「`Log in to Poolside`」가 터미널에서 `pool login`을 돌린다. Zed Agent에 넣은 API 키는 External Agent를 설정하지 않는다([external-agents.md L45-121, L146-165][z-doc]). v1 `authMethods`의 `agent` · `terminal`은 v2 모양으로 옮겨 다루고, 옛 `_meta["terminal-auth"]`도 읽는다([`auth_methods.rs`][z-auth]).
- **설정의 경계.** Zed 문서의 표: model · auth · native skills · instructions는 「Usually owned by the External Agent」다. Zed의 MCP 서버는 「May be forwarded over ACP」이고, Runtime이 제 MCP 설정도 읽을 수 있다([external-agents.md L129-144][z-doc]).
- **세션 가져오기.** `session/list`로 Runtime의 세션을 Zed의 Thread History로 가져온다. cwd가 없는 세션은 건너뛴다(L194-202).

### 3.2 JetBrains

출처: [AI Assistant ACP 문서][jb-doc](last modified 2026-10-07). 소스는 공개되어 있지 않아 문서만 읽었다.

- **설치.** AI Chat의 chat mode 선택에서 「Install From ACP Registry」를 고르거나, Settings | Tools | AI Assistant | Agents로 간다. IDE가 Runtime 파일을 받고, 필요하면 Node.js · Python runtime을 받아 관리한다(이미 맞는 것이 있으면 다시 쓴다).
- **판 올리기.** 새 판이 있으면 registry 목록에 파란 점이 뜬다. 사람이 Agents 설정에서 Update를 누른다.
- **로그인.** 「Agents from the registry support the authentication flow」. 처음 쓸 때 API 키를 물을 수 있다고 적는다. custom Runtime은 보통 터미널에서 Runtime을 띄워 로그인한다.
- **custom.** `~/.jetbrains/acp.json`의 `agent_servers`(`command` · `args` · `env`)에 둔다. `default_mcp_settings`로 사용자 MCP 서버(`use_custom_mcp`, 기본 true)와 IDE 내장 MCP 서버(`use_idea_mcp`, 기본 false)를 Runtime에 넘길지 정한다.
- **JetBrains 전용 view.** 문서에는 없지만 registry build가 만든다(§1.2). Node 판을 sha256과 함께 고정해 주고(`environments.node`), `claude-acp`를 npx와 `--hide-claude-auth`로 바꾼다. `bundled` 표식의 뜻은 문서에서 찾지 못했다.

### 3.3 registry CI

CI의 [`verify_agents.py`][reg-verify]와 [`client.py`][reg-client]는 가장 작은 참고 client다. 받고 → 풀고(또는 npx) → `initialize` 한 번을 보내고 → `authMethods`를 읽는다. 클라이언트가 해야 할 일의 최소 범위가 여기서 보인다.

---

## 4. ACP가 모든 Runtime에 보장하는 것과 아닌 것

### 4.1 바닥(capability 없이 MUST)

출처: [initialization.mdx L249-327][init], [session-setup.mdx][setup].

- `initialize`. client는 지원하는 가장 높은 `protocolVersion`(정수, v1 = `1`)을 보낸다. Runtime은 같은 판이나 제가 지원하는 가장 높은 판으로 답한다(L87-101).
- `session/new`(`cwd` 절대 경로, `mcpServers`), `session/prompt`, `session/cancel`, `session/update`(L323-327).
- 프롬프트의 `text`와 `resource_link` 블록(L277-279).
- stdio MCP 서버. `command`는 절대 경로이고 `args` · `env`가 필수 필드다([session-setup.mdx L455-509][setup]).
- `cwd`는 「MUST be used for the session regardless of where the Agent subprocess was spawned」(L436-445).
- 알리지 않은 capability는 「UNSUPPORTED」로 친다(L105-109). 새 capability를 더하는 것은 breaking change가 아니다.

### 4.2 Runtime이 capability로 알리는 선택 기능

| 기능 | 알아보는 곳 (`initialize` 응답) | claude-agent-acp | codex-acp | gemini (matrix) |
| --- | --- | --- | --- | --- |
| `session/load` (기록을 다시 흘림) | `agentCapabilities.loadSession` | 있음 | 있음 | 있음 |
| `session/resume` (기록 없이 이어 붙음, 2026-04-22 stable) | `sessionCapabilities.resume` | 있음 | 있음 | 없음 |
| `session/list` (2026-03-09 stable) | `sessionCapabilities.list` | 있음 | 있음 | 없음 |
| `session/close` · `session/delete` · `session/set_title` | `sessionCapabilities.close` · `delete` · `title` | 있음 | 있음 | 모름 |
| `additionalDirectories` (2026-06-01 stable) | `sessionCapabilities.additionalDirectories` | 있음 | 있음 | 모름 |
| `systemPrompt` (2026-11-06 stable) | `sessionCapabilities.systemPrompt`(`mode.override`) | append + override | append만 | 모름 |
| `logout` · `auth/status` | `agentCapabilities.auth.logout` · `status` | 있음 | 있음 | 모름 |
| HTTP · SSE MCP | `mcpCapabilities.http` · `sse` | 둘 다 | http만 | 모름 |
| 프롬프트 이미지 · 오디오 · 내장 리소스 | `promptCapabilities.image` · `audio` · `embeddedContext` | image, embeddedContext | image, embeddedContext | 모름 |
| `session/fork` (RFD Draft, unstable) | `sessionCapabilities.fork` | 있음 | 있음 | 없음 |
| `session/options` (RFD Preview, unstable) | `sessionCapabilities.options` | 있음 | 조건부 | 모름 |
| MCP-over-ACP (RFD Draft) | `mcpCapabilities.acp` | 있음 | 조건부 | 모름 |

출처: [initialization.mdx L249-381][init], [session-setup.mdx][setup], [session-list.mdx][list], [MCP-over-ACP RFD][rfd-mcp-acp], [session-options RFD][rfd-options](2026-12-07 Preview), adapter의 [initialize][c-init] · [initialize][x-init], [matrix][reg-matrix], RFD 상태는 [docs.json][docs-json]의 RFD 묶음(Completed · Preview · Draft)이다. 「모름」은 matrix가 보지 않는 항목이다.

- 쓰기 전에 확인하라는 규칙이 명세에 있다. 「Clients MUST only send `additionalDirectories` when the Agent advertises `sessionCapabilities.additionalDirectories`」(session-setup L362). `systemPrompt`, `session/load` · `resume` · `close` · `list`도 같은 꼴이다.
- `session/load`만 최상위 `loadSession`이고 나머지는 `sessionCapabilities` 아래다. 「This will be unified in future versions」(L378-380).

### 4.3 client가 알리는 capability

client가 알려야 Runtime이 쓸 수 있는 것들이다([initialization.mdx L117-247][init]).

- `fs.readTextFile` · `writeTextFile`, `terminal`: Runtime이 client의 파일 · 터미널을 쓴다. 알리지 않으면 Runtime은 terminal 메서드를 부르면 안 된다(MUST NOT)([terminals.mdx L8-26][terminals]). 그러면 Runtime은 제 도구로 파일과 셸을 다룬다.
- `auth.terminal`: terminal 로그인 방법을 받겠다는 뜻이다.
- `elicitation.form` · `url`: Runtime이 구조화된 질문 · URL 흐름을 client에 맡긴다.
- `plan`, `session.configOptions.boolean`, `session.compaction`, `session.notices`, `subagents`: 알려야 그 update가 온다.

### 4.4 표준이지만 내용은 Runtime이 정하는 것

- **permission 요청.** Runtime이 도구를 쓰기 전에 `session/request_permission`을 보낼 「수 있다(MAY)」([tool-calls.mdx L135-251][toolcalls]).
  - 선택지 `kind`는 `allow_once` · `allow_always` · `reject_once` · `reject_always`다. 턴이 취소되면 client는 `cancelled`로 답한다(MUST).
  - 「The Agent owns remembered decisions」. allow/reject_always를 어디까지 기억할지는 Runtime이 정한다.
  - 어떤 도구 호출에서 묻는지는 명세가 정하지 않는다. mode가 정하는 경우가 많다.
- **config option · mode.** `configOptions`는 select · boolean 선택자 목록이고 `session/set_config_option`으로 바꾼다. `category`는 `mode` · `model` · `model_config` · `speed` · `thought_level`이고 UX용이다(MUST NOT required for correctness)([session-config-options.mdx L211-232][config]).
  - 값은 Runtime이 정한다. claude-agent-acp의 mode는 `default`(Manual) · `acceptEdits` · `plan` · `auto` · `bypassPermissions`다([`session-mode.ts`][c-modes]). codex-acp는 `read-only` · `workspace-write` · `agent`(Auto review) · `agent-full-access` · `permission-profile:<id>` 등이다([`AgentMode.ts`][x-modes], [README L79-90][x-readme]).
  - 옛 `modes` API는 config option으로 대체되는 중이고, 둘 다 보내라고 권한다(L473-484).
- **slash command.** Runtime이 `available_commands_update`로 목록(`name` · `description` · `input.hint`)을 보내고, 바뀔 때마다 다시 보낸다([slash-commands.mdx L10-73][commands]). 부를 때는 `/name …` 글을 프롬프트로 보낸다.
  - skill도 대개 command로 온다. 그런데 표시 방식이 Runtime마다 다르다. Claude는 skill 이름 그대로, Codex는 `$name`, goose는 `_meta.commandType: "Skill"`, Qwen은 `_meta.availableSkillDetails`다. skill 전용 타입은 v2용 Draft RFD다([agent-skills RFD][rfd-skills] 표).
- **`additionalDirectories`의 뜻.** 명세는 「effective root set」을 넓힌다고만 한다. 「It confines shell commands only when a sandbox enforces it」([session-setup.mdx L445-453][setup]).
  - claude-agent-acp에서는 `--add-dir`(파일 접근 + skill · command · agent 싣기)이 된다.
  - codex-acp에서는 쓰기 가능한 root + `.agents/skills` extra root + 세션 trust가 된다.
  - 자세한 것은 [앞 조사 「ACP adapter를 거칠 때」][prev].
- **`systemPrompt`.** `append`는 Runtime의 지시문에 덧붙인다. `override`는 기본 지시문을 갈아 끼우되 `AGENTS.md` · skill 목록 같은 작업공간 맥락은 남을 수 있다(MAY)(L364-422).
- **`mcpServers`의 이름 충돌.** 명세에 규칙이 없다. codex-acp는 Codex 설정에 같은 이름이 있으면 ACP 쪽을 건너뛴다([앞 조사][prev]).
- **확장.** `_meta` 필드와 `_`로 시작하는 메서드로 표준 밖 기능을 낸다. 표준 타입의 최상위에 새 필드를 두면 안 된다(MUST NOT). 확장은 capability의 `_meta`로 알리라고 권한다([extensibility.mdx L6-47, L115-130][ext]).
  - claude-agent-acp의 `_meta.claudeCode.options`, 두 adapter의 JetBrains 「AIR」 확장(`_meta.jetbrains.air`), `_session/steering` 등이 그 예다.

### 4.5 Runtime마다 다른 것 (ACP가 정하지 않음)

- **설정 로딩.** 지시문(`CLAUDE.md` · `AGENTS.md`), skill, subagent, MCP 설정, hooks를 어디서 찾고 무엇이 이기는지는 Runtime이 정한다. Claude Code와 Codex는 [앞 조사][prev] 요약 1-8에 있다. 다른 Runtime은 이번에 조사하지 않았다.
- **읽기 전용 강제 · sandbox.** ACP에는 「이 root는 읽기만」 같은 표현이 없다. 앞 조사가 보인 것처럼 Claude는 deny 규칙과 sandbox, Codex는 쓰기 root와 Seatbelt로 강제하며 방식이 서로 다르다. codex-acp로는 「설정은 싣되 쓰기는 막는」 추가 폴더를 표현할 수 없다.
- **로그인 저장소.** 로그인 정보를 어디에 두는지(Keychain, `~/.codex/auth.json` …)는 Runtime의 일이다. client는 `auth/status`로 상태만 본다.
- **세션 저장.** `session/delete` 문서는 저장과 보존 정책을 Runtime에 둔다(「leaving storage and retention policy to the Agent」, [updates.mdx][updates] 2026-06-05).

### 4.6 ACP v2

- v2는 2026-11-20에 Preview가 됐다. 「not frozen」이다([announcement][v2-preview]).
- 버전은 `initialize`의 `protocolVersion`으로 연결마다 협상한다. v1 client에게는 달라지는 것이 없다. 「Adding v2 support still should not mean dropping v1. v1-only Agents and Clients will be common for some time.」
- v2에서 바뀌는 것: prompt가 턴을 쥐지 않는다(응답은 `messageId`), `idempotencyKey`, resume replay의 `replay_complete`, subagent가 baseline, `auth/login` · `auth/logout`, 더 엄격한 오류 코드 등.
- claude-agent-acp와 codex-acp는 v1과 v2를 함께 낸다. Zed는 v2를 beta flag 뒤에 두었다. registry CI와 matrix는 `protocolVersion: 1`로 잰다.

---

## 5. Atelier v1 코드에 주는 함의 (사실만)

### 5.1 v1이 지금 하는 일

- **Runtime은 닫힌 둘이다.** `discovery::Agent`는 `Claude` · `Codex` 두 갈래이고, `atelier_core::Runtime`(`ClaudeCode` · `Codex`)에서 온다. 기록과 화면에는 `claude` · `codex`로 적힌다(`discovery.rs` L10-48).
- **찾기.** 로그인 셸의 PATH에서 실행 파일을 찾는다. 상대 경로 자리는 보지 않는다(`discovery.rs` L110-138).
  - Claude는 `claude` 하나를 찾는다. 없으면 `curl -fsSL https://claude.ai/install.sh | bash`를 안내한다.
  - Codex는 `codex-acp`, `codex`, `node` 셋을 찾는다. 없으면 각각 `npm i -g @agentclientprotocol/codex-acp@2.2.2`, `curl … codex/install.sh | sh -s -- --release 0.162.1`, `brew install node`를 안내한다(L27-36, L56-84).
- **판.** codex-acp는 시험한 판 2.2.2, codex는 0.162.1이다. 연 판이 다르면 Runtime 경고 줄을 남긴다(`tested.rs`). 변환기는 `agentInfo.version`이 앱 판과 다르면 세션 열기를 실패시킨다(`host.rs` L978, `runtime.rs` L673-683).
- **띄우기.** 출처: `host.rs` L87-88, L951-998.
  - Claude는 앱 실행 파일 자신(`current_exe acp-claude`)을 변환기로 띄우고, `_meta.atelier{claudePath, permissionMode, model, effort}`를 넘긴다.
  - Codex는 찾은 `codex-acp`를 인자 없이 띄우고 `CODEX_PATH`로 사용자의 `codex`를 준다. `_meta`는 없다.
- **initialize.** `fs`와 `terminal`을 끄고 `plan: {}`를 알린다. `elicitation`과 `auth.terminal`은 알리지 않는다(`runtime.rs` L795-812). 세션은 resume → load → new 순으로 열고, 알리지 않은 단계는 건너뛴다(`runtime.rs` L654-718). `additionalDirectories`는 capability를 보지 않고 보낸다(`runtime.rs` L687-689). 변환기 자신은 그 capability를 알리지 않는다(`machine.rs` L958-965).
- **Thread 도구.** 앱의 도구 중계 서버(`current_exe thread-tools`, stdio)를 두 Runtime 모두의 `mcpServers`에 넣는다(`host.rs` L124, `host/thread.rs` L1153-1155). 받은 permission 요청은 모두 앱의 판정(`gate.rs`)을 지난다.
- **로그인.** 출처: `login.rs` L1-90.
  - 확인: Claude는 `claude auth status --json`의 `loggedIn`, Codex는 `codex login status`의 exit code다.
  - 로그인: 화면이 Terminal.app에 `claude auth login` · `codex login`을 친다.
  - `-32000`을 받으면 「로그인 필요」로 쥐고 있다가, 확인이 「됨」이 되면 다시 띄운다.
- **변환기(`translator`).** `claude -p --input-format stream-json …` 하나를 쥐고 stream-json과 ACP 사이를 옮긴다. 줄 수는 `translator.rs` 257, `machine.rs` 1084, `stream.rs` 407, `mcp_flags.rs` 57이고, 시험 `machine/tests.rs`가 2464다. 하는 일은 이렇다(`machine.rs` L1-25, L276-380).
  - 띄우기 플래그: `--permission-prompt-tool stdio`, `--add-dir`, `--permission-mode`, `--model`, `--effort`, `--mcp-config`, `--allowedTools`, `--session-id` / `--resume`.
  - `can_use_tool` ↔ `session/request_permission`. `ExitPlanMode` → `switch_mode` 요청. `AskUserQuestion` → 물음을 실은 permission 요청.
  - `set_mode` · `set_config_option` → `set_permission_mode` · `set_model`.
  - `initialize` 응답의 `account`(email · 조직 · 플랜)와 `plugins[].path`를 가린다(`redact`).
  - Atelier 전용 `session_info_update._meta.atelier.discardMessage` · `outOfTurn`을 낸다(`translator.rs` L44-47, `machine.rs` L1080).
  - `authMethods: []`, `loadSession` + `resume`을 알린다.

### 5.2 registry에서 띄우면 `discovery.rs`에서 바뀌는 것

- **Runtime이 열린 목록이 된다.** 두 갈래 enum 대신 registry의 문자열 `id`(`claude-acp`, `codex-acp`, `gemini` …)가 이름이 된다. 기록과 화면의 이름(`claude` · `codex`)과도 다르다.
- **「PATH에서 찾기」가 「받아서 깔기」가 된다.** `npx`면 Node(와 npm 캐시 · 설치 폴더), `uvx`면 uv, `binary`면 내려받기 · 압축 풀기 · 실행 권한 · (있으면) sha256 확인이 든다. 설치 안내 문구(`install`) 대신 client가 그 일을 한다. 아니면 사람에게 시킨다.
- **Codex 셋 찾기가 사라진다.** registry의 codex-acp는 판 고정 npx 패키지(`@agentclientprotocol/codex-acp@2.14.1`)다. 그 안에 `@openai/codex` ^0.177.3이 함께 온다. 사용자의 `codex`(공식 설치 스크립트 판)를 쓰려면 지금처럼 `CODEX_PATH`를 주어야 한다. 그 판과 adapter가 기대하는 판이 맞는지는 client가 따로 봐야 한다.
- **「시험한 판」의 뜻이 바뀐다.** registry `latest`의 판은 매시간 바뀔 수 있다. v1의 `CODEX_ACP_TESTED = "2.2.2"`과 지금 registry의 2.14.1 사이는 이미 멀다. 판을 고정하려면 snapshot URL이나 앱이 든 판 목록이 필요하다.
- **로그인 확인이 Runtime 명령에서 ACP로 옮겨 간다.** 모든 registry Runtime은 `authMethods`를 낸다. `auth.status`를 알리는 Runtime이면 `auth/status`로 로그인 상태를 묻는다(claude-agent-acp, codex-acp는 알린다. 다른 Runtime은 모름). 로그인 명령도 Runtime마다 다른 명령을 앱이 아는 대신 `authenticate(methodId)`(agent) 또는 「같은 명령 + `args` · `env`를 터미널에서」(terminal)가 된다. terminal 방법을 받으려면 client가 `auth.terminal`을 알려야 한다.

### 5.3 Claude를 `claude-agent-acp`로 띄우면 `translator`에서 바뀌는 것

| v1 변환기가 하는 일 | `claude-agent-acp`에서 |
| --- | --- |
| `claude -p` 띄우기와 플래그 | adapter가 Agent SDK로 Claude CLI를 띄운다. 모드 · 모델은 `configOptions` · `session/set_config_option`이나 비표준 `_meta.claudeCode.options`로 준다([앞 조사][prev] 요약 7). `_meta.atelier.*`는 읽지 않는다 |
| 사용자의 `claude`(`claudePath`) | 기본은 adapter가 가져온 Claude CLI다. 사용자 것을 쓰려면 `CLAUDE_CODE_EXECUTABLE`(2.1.328 이상) |
| `--permission-prompt-tool stdio` → `session/request_permission` | `canUseTool` → `session/request_permission`. 어느 호출이 오는지는 mode가 정한다(`acceptEdits`는 root 안 편집을 묻지 않는다, [앞 조사][prev] Claude 3절) |
| `AskUserQuestion` → 물음을 실은 permission 요청 | client가 `elicitation.form`을 알리면 form elicitation이다. 알리지 않으면 `AskUserQuestion` 도구를 꺼 버린다([`v1/acp-agent.ts` L10942-10953][c-ask]) |
| `ExitPlanMode` → `switch_mode` 요청 | adapter가 다룬다(`src/exit-plan.ts`). 모양이 v1과 같은지는 확인하지 않았다 |
| resume · load = `--resume` | `loadSession`, `resume`, `list`, `close`, `delete`, `fork`(unstable)을 알린다 |
| `--add-dir` | ACP `additionalDirectories`(capability를 알린다) → SDK `additionalDirectories` = `--add-dir` |
| `--mcp-config`로 Thread 도구 서버 | ACP `mcpServers`(stdio · http · sse · acp)를 받는다 |
| system prompt를 건드리지 않음 | `systemPrompt` `append` · `override`를 받는다. 안 보내면 기본이다 |
| `authMethods: []`, 로그인은 앱이 | `auth.terminal`(또는 `_meta["terminal-auth"]`)을 알린 client에게 terminal 방법을 낸다. `auth/status` · `logout`이 있다 |
| account · plugin path 가리기 | adapter는 가리지 않는다. `auth/status`가 email · 조직을 싣는다(명세는 client가 로그에 남기지 말라고 한다) |
| 앱 판과 같은 `agentInfo.version` 검사 | adapter의 판은 registry가 정한다(0.117.1). 같은 검사는 성립하지 않는다 |
| `_meta.atelier.discardMessage` · `outOfTurn` | 없다. 이 키를 읽는 호스트 쪽(`host/chunks` 등)은 다른 신호가 필요하다. adapter가 대신 무엇을 내는지는 확인하지 않았다 |
| 세션 하나 = 변환기 하나 = `claude` 하나 | adapter 프로세스 하나가 여러 세션을 다룰 수 있다(`session/list` · `close`). 프로세스와 세션을 몇 대 몇으로 둘지는 client가 정한다 |

### 5.4 공통으로 바뀌는 것

- **capability 확인이 필요해진다.** v1은 두 Runtime의 동작을 실측해 맞췄다. 임의의 Runtime이면 `additionalDirectories` · `systemPrompt` · `resume` · `load` 등을 `initialize` 응답으로 확인하고 갈라야 한다(§4.2).
- **Thread 도구(앞으로 bot 도구)를 넘기는 길.** v1처럼 stdio MCP 서버를 `mcpServers`에 넣는 길은 ACP 바닥(MUST)이라 모든 Runtime에서 된다. MCP-over-ACP(`type: "acp"`)는 Draft RFD이고, 두 adapter만 알린다.
- **`fs` · `terminal`을 끄는 v1 방식은 그대로 쓸 수 있다.** 명세상 Runtime은 알리지 않은 client 기능을 쓰지 않는다. 다만 그 대신 Runtime 제 도구가 디스크와 셸을 직접 다루므로, 경계는 Runtime의 sandbox · mode에 달린다.

---

## 6. 확인하지 못한 것

- registry `latest`의 CDN 이용 조건 · 호출 제한. 문서에서 찾지 못했다.
- `registry.json`의 `extensions` 키(늘 빈 배열)의 쓰임새. 스키마에도 없다.
- `claude-acp`의 registry `license: "proprietary"`와 저장소 Apache-2.0이 다른 까닭.
- adapter가 가져온 Claude CLI가 사용자가 따로 깐 `claude`와 같은 로그인(macOS Keychain · `~/.claude`)을 읽는지. adapter는 「the store is exactly the agent-owned login」이라고만 적는다. 실측하지 않았다.
- Gemini CLI와 다른 Runtime의 `additionalDirectories` · `systemPrompt` · `auth.status` · MCP transport 지원. matrix가 보지 않고, 소스도 읽지 않았다.
- Zed가 uvx 항목을 어떻게 다루는지. 두 파일에서 `uvx`를 찾지 못했을 뿐이다.
- JetBrains 쪽의 설치 위치, 판 고정, `bundled` 표식의 뜻. 소스가 없고 blog는 403이었다.
- claude-agent-acp의 `ExitPlanMode` 처리 모양, 그리고 v1의 `discardMessage` · `outOfTurn`에 해당하는 신호가 있는지.
- registry로 띄운 codex-acp(번들 `codex` ^0.177.3)가 v1이 실측한 동작(git 자리 쓰기 root, `-32000` 시점 등)과 같은지.

---

## 아틀리에에 주는 선택지

결정이 아니라 위 사실에서 나오는 갈래를 적는다.

### Runtime 목록을 어디서 얻나

1. CDN `latest/registry.json`을 그대로 받는다. Zed처럼 한 시간마다 다시 받고 캐시한다.
2. 판 고정 snapshot(`…/v1/v<날짜>-<커밋>/registry.json`)을 앱 판에 묶어 받는다.
3. registry는 참고만 하고, 앱이 고른 항목(예: Claude · Codex · Gemini)만 앱 안에 둔다.
4. 위 가운데 하나에 더해, 사람이 `command` · `args` · `env`로 직접 등록하는 custom Runtime을 함께 둔다(Zed · JetBrains 방식).

### 어떻게 깔고 띄우나

1. 앱(데몬)이 `npx` · `uvx` · `binary`를 직접 처리한다. Node · uv를 앱이 관리할지, 사용자 것을 쓸지가 다시 갈린다.
2. 사용자가 PATH에 깐 것만 쓴다(v1 방식). registry 항목은 설치 안내 문구로만 쓴다.
3. binary만 앱이 받고, npx · uvx는 사용자 환경에 맡긴다.

### 판

1. registry `latest`를 따른다(매시간 바뀔 수 있다).
2. 앱이 시험한 판을 고정하고, 새 판은 알리기만 한다(Zed · JetBrains의 「새 판 있음」).
3. Runtime별로 다르게 한다(예: Claude · Codex는 고정, 나머지는 latest).

### Claude 연결

1. v1 변환기(`claude -p` stream-json)를 그대로 둔다. registry 밖 custom Runtime처럼 다룬다.
2. registry의 `claude-acp`(`claude-agent-acp`)로 바꾼다. 다시 갈린다:
   - adapter가 가져온 Claude CLI를 쓴다.
   - `CLAUDE_CODE_EXECUTABLE`로 사용자의 `claude`를 쓴다(2.1.328 이상).
3. 둘을 함께 두고 고르게 한다.

### Codex 연결

1. v1처럼 PATH의 `codex-acp` + `CODEX_PATH`로 사용자의 `codex`를 쓴다.
2. registry의 npx 패키지를 그 안의 `codex`와 함께 쓴다.
3. registry 패키지를 쓰되 `CODEX_PATH`로 사용자의 `codex`를 준다.

### 로그인 UX

1. ACP 표준으로 한다: `authMethods` → `agent`면 `authenticate`, `terminal`이면 Terminal.app에서 「같은 명령 + `args` · `env`」. 상태는 `auth/status`. client는 `auth.terminal`을 알린다.
2. v1처럼 Runtime마다 앱이 아는 명령(`claude auth status` · `codex login` …)을 쓴다. 아는 Runtime에만 된다.
3. 둘을 섞는다. 아는 Runtime은 앱 명령, 나머지는 ACP 표준.

### 어느 기능을 모든 Runtime에 기대나

1. ACP 바닥(§4.1)만 기대고, 나머지는 capability가 있을 때만 화면에 낸다.
2. 일정 capability(예: `resume` 또는 `loadSession`, `additionalDirectories`)를 「아틀리에가 지원하는 Runtime」의 조건으로 둔다.
3. 특정 Runtime 전용 확장(`_meta.claudeCode.options`, AIR 확장)도 쓴다. 그 Runtime에서만 되는 기능이 생긴다.

### bot · Thread 도구를 넘기는 길

1. stdio MCP 서버를 `mcpServers`에 넣는다(v1 방식, 모든 Runtime의 바닥).
2. MCP-over-ACP(`type: "acp"`)를 쓴다. Draft이고 두 adapter만 알린다.
3. HTTP MCP를 쓴다(`mcpCapabilities.http`를 알린 Runtime만).

### client 기능을 어디까지 알리나

1. v1처럼 `fs` · `terminal` · `elicitation`을 끈다. claude-agent-acp에서는 `AskUserQuestion`이 꺼지고, codex-acp에서는 device code 로그인이 빠진다.
2. `elicitation.form`(과 `url`)을 알리고 질문 · URL 흐름 화면을 만든다.
3. `fs` · `terminal`까지 알려 Runtime의 파일 · 셸 접근을 앱이 중계한다.

### 프로토콜 판

1. v1만 말한다.
2. v1을 기본으로 하고 v2를 opt-in으로 둔다(Zed 방식).
3. v2를 기본으로 하고 v1로 내려간다. v2는 아직 Preview다.

### scope 설정 싣기와 읽기 전용

1. Runtime과 상관없는 길만 쓴다: `additionalDirectories` + `systemPrompt`(append). 실리는 것과 쓰기 경계가 Runtime마다 달라진다(§4.4, [앞 조사][prev]).
2. 아는 Runtime(Claude · Codex)은 앞 조사의 Runtime별 길을 쓰고, 나머지 Runtime은 1을 쓴다.
3. 읽기 전용 강제를 Runtime에 맡기지 않고, 앱이 permission 요청 판정(v1 `gate.rs`)으로 가른다. 이것은 Runtime이 permission을 묻는 호출에만 걸린다.
