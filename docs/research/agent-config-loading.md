# Claude Code·Codex가 에이전트 설정을 찾고 싣는 방식

조사 티켓: #679 (지도 #663). 조사일: 2026-12-13.

이 문서는 사실과 선택지만 적는다. 「scope의 설정을 runtime에 싣는 방법」의 결정은 #680이 내린다.

읽은 원본:

| 대상 | 원본 | 판 · 날짜 |
| --- | --- | --- |
| Claude Code 문서 | `https://code.claude.com/docs/en/<page>.md` (memory, skills, permissions, sub-agents, mcp, settings, settings-reference, sandboxing, sandbox-reference, sandbox-setup, cli-reference, headless, env-vars, plugins-reference, plugins/loading, worktrees) | 2026-12-13에 받음. 로컬 `claude --version` = 2.1.346 |
| Claude Agent SDK 문서 | `https://code.claude.com/docs/en/agent-sdk/typescript.md`, `agent-sdk/claude-code-features.md` | 2026-12-13에 받음 |
| Codex 문서 | `https://developers.openai.com/codex/<page>.md` (guides/agents-md, skills, config-basic, config-advanced, config-reference, mcp, subagents, concepts/sandboxing, agent-approvals-security, app-server). 이 페이지들은 `learn.chatgpt.com/docs/...`로 옮겨 가는 중이라, permission profile 문서는 `https://learn.chatgpt.com/docs/permissions.md`를 읽었다 | 2026-12-13에 받음. 로컬 `codex --version` = 0.162.1 |
| `openai/codex` 소스 | `git clone --depth 1` | [`6837a0f9`](https://github.com/openai/codex/tree/6837a0f91427b6e31a8b360befacdab0552bbc36) (2026-12-13, main) |
| `agentclientprotocol/claude-agent-acp` (옛 `zed-industries/claude-code-acp`) | `git clone --depth 1` | [`c0afbf7f`](https://github.com/agentclientprotocol/claude-agent-acp/tree/c0afbf7fe8d93a6b4524edda5cfa130e009d5a1f) (2026-12-12), 0.117.1, `@anthropic-ai/claude-agent-sdk` 0.3.341 |
| `agentclientprotocol/codex-acp` (옛 `zed-industries/codex-acp`는 archived) | `git clone --depth 1` | [`56c0e719`](https://github.com/agentclientprotocol/codex-acp/tree/56c0e719d02c86999245c9c1a7ebff36a926ad47) (2026-12-12), 2.14.1, `@openai/codex` ^0.177.3 |
| ACP 명세 | `agentclientprotocol/agent-client-protocol`, `git clone --depth 1` | [`6cfd016a`](https://github.com/agentclientprotocol/agent-client-protocol/tree/6cfd016aa671d049c7ae35a0354f09b68168050c) (2026-12-11) |
| Atelier v1 | `git show v1-final:<path>` | `v1-final` = `2cc654f9` (2026-11-03) |

빌드하거나 실행한 것은 없다. `claude --help`, `codex --help`, `codex exec --help`로 플래그 목록만 읽었다.

판 차이를 조심해야 한다. Codex 소스는 main(2026-12-13)이고, 로컬 `codex`와 v1이 시험한 판은 0.162.1이며, 최신 codex-acp는 `@openai/codex` ^0.177.3에 기댄다. 소스에서 읽은 app-server 기능(`skills/extraRoots/set` 등)이 0.162.1에 있는지는 확인하지 않았다.

---

## 요약

1. **Claude Code의 `--add-dir`은 「파일 접근」이고 설정은 일부만 싣는다.** 추가 폴더의 `.claude/skills`, `.claude/commands`, `.claude/agents`는 읽힌다. `CLAUDE.md`, `.claude/rules`, `CLAUDE.local.md`는 `CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD=1`일 때만 읽힌다. 추가 폴더의 `AGENTS.md`, `.mcp.json`, hooks, 나머지 settings는 읽히지 않는다. settings의 `permissions.additionalDirectories`는 파일 접근만 준다. Agent SDK의 `additionalDirectories`는 `--add-dir`로 넘어가므로 플래그와 같게 동작한다.
2. **Claude Code에서 이름이 겹치면 대체로 프로젝트가 이긴다.** 추가 폴더의 skill이 프로젝트(또는 personal/enterprise) skill과 이름이 겹치면 추가 폴더 쪽이 `/<prefix>:<name>`으로 밀려난다. command도 프로젝트 쪽이 이긴다. 다만 subagent와 MCP 서버에서 추가 폴더·`--mcp-config`가 프로젝트와 겹칠 때의 규칙은 문서에 없다. `CLAUDE.md`는 겹침 규칙이 없다. 모두 이어 붙이고, 상위 폴더 것을 먼저, cwd에 가까운 것을 나중에 싣는다.
3. **Claude Code에는 cwd 밖 설정을 싣는 다른 길도 있다.** `--plugin-dir` · `CLAUDE_CODE_PLUGIN_DIRS` · SDK `plugins`로 싣는 plugin의 skill은 `/plugin:skill`로 namespace가 붙어 이름이 겹치지 않는다. 대신 plugin의 `CLAUDE.md`는 읽히지 않는다. 그 밖에 `--mcp-config`, `--agents`, `--settings`, `--append-system-prompt-file`이 있다. `CLAUDE.md`는 cwd의 모든 상위 폴더에서도 읽히므로, 작업공간 루트 같은 상위 폴더에 두는 길도 있다. skill과 subagent는 저장소 루트까지만 위로 찾는다.
4. **Codex는 cwd 밖의 설정을 거의 찾지 않는다.** `AGENTS.md`는 project root(기본 `.git`)에서 cwd까지만 찾는다. `.agents/skills`도 cwd에서 저장소 루트까지만 찾는다. `.codex/config.toml`과 `.codex/agents`는 trusted project일 때 project layer로 읽힌다. `--add-dir`은 쓰기 가능한 root를 더할 뿐, 설정은 하나도 싣지 않는다. cwd 밖 설정을 싣는 길은 이렇다: `-c key=value`(가장 높은 layer), `--profile`, `CODEX_HOME`, `developer_instructions`, app-server `thread/start`의 `config` · `developerInstructions`, app-server의 `skills/extraRoots/set`. 마지막 것은 서버 전체에 걸린다.
5. **Codex는 이름이 겹쳐도 skill을 합치지 않는다.** 둘 다 목록에 뜬다. config 값과 custom agent는 cwd에 가까운 layer가 이긴다. 다만 `-c`나 app-server `config`로 넣은 값은 프로젝트보다 높은 layer라 프로젝트를 이긴다. `project_root_markers`는 project layer에서는 바꿀 수 없고 user · CLI layer에서만 바꿀 수 있다. 이것으로 `AGENTS.md`와 skill을 찾는 범위를 작업공간 루트까지 넓힐 여지가 있다(아래 함의 참고, 검증 안 됨).
6. **읽기 전용을 강제하는 단위가 둘이 다르다.**
   - Claude Code: built-in 파일 도구는 `Edit(//abs/path/**)` deny 규칙으로 막는다. 이 규칙은 sandbox의 `denyWrite`에도 합쳐진다. 그런데 **`--add-dir`로 넣은 폴더는 sandbox에서 기본으로 쓰기 가능**하고, `acceptEdits` 모드에서도 편집이 자동 승인된다. 그래서 deny 규칙이 꼭 필요하다. sandbox가 꺼져 있으면 Bash와 스크립트가 deny 규칙을 비켜 갈 수 있다.
   - Codex: 읽기는 기본으로 디스크 전체에 열려 있다. 쓰기는 「cwd + `--add-dir` + `writable_roots`」로만 제한되며, macOS에서는 Seatbelt가 막는다. `apply_patch`도 같은 경계로 판정한다. 그러니 **읽기 전용으로 둘 프로젝트는 add-dir에 넣지 않으면 된다**. 대신 그 프로젝트의 설정도 실리지 않는다.
7. **ACP를 거쳐도 claude-agent-acp는 거의 잃지 않는다.** ACP 표준 `additionalDirectories`는 SDK `additionalDirectories`, 곧 `--add-dir`이 된다. `systemPrompt`(append/override)도 받는다. 나머지 SDK 옵션은 비표준 `_meta.claudeCode.options`로 넘긴다(`plugins`, `settings`, `agents`, `env`, `settingSources`, `strictMcpConfig`, `extraArgs` …). 어댑터가 쥐어 덮어쓸 수 없는 것은 `cwd`, `permissionMode`, `canUseTool`뿐이다.
8. **codex-acp는 ACP `additionalDirectories`를 세 곳에 쓴다.** (a) 쓰기 가능한 root(`sandbox_workspace_write.writable_roots`, `runtimeWorkspaceRoots`), (b) 각 폴더의 `.agents/skills`를 app-server 전체의 skill extra root로, (c) 그 세션 동안 trusted. 그래서 **codex-acp로는 「설정은 싣되 쓰기는 막는」 추가 폴더를 만들 수 없다.** 예외는 모드가 `read-only`일 때다. 추가 폴더의 `AGENTS.md`는 실리지 않는다. ACP `mcpServers`는 Codex 설정에 이미 있는 이름이면 건너뛴다. 그러니 Codex 쪽(user/project) 설정이 이긴다. `systemPrompt`는 append만 되며 `developerInstructions`로 간다.
9. **v1은 이렇게 했다.**
   - Claude: 자체 변환기가 `claude -p --input-format stream-json …`를 띄웠다. 읽는 범위의 프로젝트 전부와 spec 폴더를 `--add-dir`로 넘겼고, 쓰기 경계는 앱의 판정(`--permission-prompt-tool stdio`)이 갈랐다. `CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD`는 주지 않았다. 그래서 추가 폴더의 `CLAUDE.md`는 실리지 않았고, skill · command · agent는 실렸다.
   - Codex: codex-acp에 `cwd`와 추가 폴더만 넘겼다. 추가 폴더는 spec 폴더와 worktree의 git 자리 넷이고, 둘 다 쓰기용이다. 읽기 전용 프로젝트는 넘기지 않았다. Codex가 디스크 전체를 읽을 수 있기 때문이다.

---

## Claude Code

### 1. 어디서 찾나

| 종류 | 찾는 곳 | 출처 |
| --- | --- | --- |
| 지시문 `CLAUDE.md` · `CLAUDE.local.md` | managed → `~/.claude/CLAUDE.md` → cwd와 **모든 상위 폴더**(파일시스템 루트 제외)의 `CLAUDE.md`, `.claude/CLAUDE.md`, `CLAUDE.local.md`. 위 폴더 것을 먼저, cwd에 가까운 것을 나중에 이어 붙인다. 하위 폴더 것은 Claude가 그 폴더의 파일을 읽거나 고칠 때 실린다. `@path` import는 최대 4단계다. cwd 밖으로 나가는 import는 대화형 세션에서 승인 대화상자를 거친다 | [memory](https://code.claude.com/docs/en/memory) 「Choose where to put CLAUDE.md files」「How CLAUDE.md files load」「Import additional files」 |
| `AGENTS.md` | 기본값 `claude-md-or-agents-md`에서는 cwd와 상위 폴더에 `CLAUDE.md` · `.claude/CLAUDE.md` · `CLAUDE.local.md`가 **하나도 없을 때만** cwd와 상위의 `AGENTS.md` · `.claude/AGENTS.md`를 읽는다. `pluginConfigs["cc-plugin-agents-md@builtin"].options.instructionFiles = "claude-md-and-agents-md"`면 둘 다 읽는다. 이 설정은 user settings, `--settings`, managed에서만 읽고 project settings에서는 무시한다. v2.1.277 이상이다. `AGENTS.override.md`와 `.agents/`는 읽지 않는다 | [memory](https://code.claude.com/docs/en/memory) 「AGENTS.md」「Choose which instruction files load」 |
| rules `.claude/rules/*.md` | `~/.claude/rules/` → cwd와 상위 폴더의 `.claude/rules/`. `paths` frontmatter가 있는 rule은 그 경로를 만질 때만 실린다. cwd 밖을 가리키는 symlink는 external import로 쳐서 승인이 필요하다 | [memory](https://code.claude.com/docs/en/memory) 「Organize rules」「Share rules across projects with symlinks」 |
| skill | enterprise(managed 폴더의 `.claude/skills`) · personal `~/.claude/skills` · project `.claude/skills`(cwd에서 **저장소 루트까지** 상위로) · nested(cwd 아래, 그 폴더 파일을 처음 만질 때) · `--add-dir` 폴더의 `.claude/skills` · plugin `skills/` · claude.ai 동기화. linked worktree에서는 worktree 루트까지만 찾는다. worktree 루트에 `.claude/skills`가 없으면 main checkout의 project skill을 읽는다(v2.1.277 이상). sandbox가 켜져 있으면 nested skill은 실리지 않는다 | [skills](https://code.claude.com/docs/en/skills) 「Choose where skills load」「Load skills in monorepos and subdirectories」, [worktrees](https://code.claude.com/docs/en/worktrees) 「What worktrees share with the main checkout」 |
| command `.claude/commands/*.md` | skill과 같은 자리이고 옛 형식이다. 같은 이름이면 skill이 이긴다 | [skills](https://code.claude.com/docs/en/skills) 「Resolve skills that share a name」 |
| subagent | managed > `--agents` JSON > project `.claude/agents/`(cwd에서 저장소 루트까지 상위로. 같은 이름이면 cwd에 가까운 것) > `~/.claude/agents/` > plugin `agents/`. `--add-dir` 폴더의 `.claude/agents/`도 읽는다 | [sub-agents](https://code.claude.com/docs/en/sub-agents) 「Choose the subagent scope」 |
| MCP 서버 | local scope(`~/.claude.json`의 프로젝트 항목) > project `.mcp.json` > user scope > plugin > claude.ai connector. 이름이 같으면 가장 높은 곳의 항목 하나를 통째로 쓰고 필드를 합치지 않는다. 문서는 `.mcp.json`을 「project root」에 둔다고 한다. 그런데 env-vars 문서의 `CLAUDE_CODE_AUTOMOUNT_ROOTS` 항목은 「상위 폴더에서 `.mcp.json`을 찾는다」고 적는다. 정확한 탐색 규칙은 확인하지 못했다 | [mcp](https://code.claude.com/docs/en/mcp) 「MCP installation scopes」「Scope hierarchy and precedence」, [env-vars](https://code.claude.com/docs/en/env-vars) |
| settings · hooks | managed > `--settings` > `.claude/settings.local.json`(git 저장소 루트) > `.claude/settings.json`(**cwd에서만, 상위 폴더 대체 없음**) > `~/.claude/settings.json`. 목록 값(`permissions.allow` 등)은 합쳐진다 | [settings](https://code.claude.com/docs/en/settings) 「Settings precedence」「Lists merge instead of overriding」, [permissions](https://code.claude.com/docs/en/permissions) 「Where output styles, hooks, and local settings load from」 |

### 2. cwd 밖 폴더의 설정을 싣는 길

**`--add-dir` / `/add-dir` / SDK `additionalDirectories`.** 문서 표를 그대로 옮긴다([permissions](https://code.claude.com/docs/en/permissions) 「Additional directories grant file access, not configuration」).

| 설정 | `--add-dir` 폴더에서 읽나 |
| --- | --- |
| `.claude/skills/` | 읽는다. live reload도 된다 |
| `.claude/commands/` | 읽는다. live reload는 없다. 이름이 겹치면 프로젝트의 command가 돈다 |
| `.claude/agents/` | 읽는다. live reload는 없다 |
| `.claude/settings.json` · `settings.local.json` | `enabledPlugins`, `extraKnownMarketplaces` 키만 읽는다. trust 조건이 붙는다 |
| `CLAUDE.md` · `.claude/rules/` · `CLAUDE.local.md` | `CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD=1`일 때만 읽는다. `paths`가 붙은 rule은 빠진다 |
| `AGENTS.md` | 읽지 않는다. 환경변수를 켜도 마찬가지다([memory](https://code.claude.com/docs/en/memory) 「Where AGENTS.md differs from CLAUDE.md」) |
| `.mcp.json`, hooks, 나머지 settings | 표에 없다. 읽지 않는다 |

- 이 동작은 `--add-dir` 플래그와 `/add-dir`에만 해당한다. settings의 `permissions.additionalDirectories`는 파일 접근만 준다.
- SDK의 `additionalDirectories`(TS) · `add_dirs`(Python)는 `--add-dir`로 넘어가므로 플래그와 같다.
- skill · command · agent는 `project` setting source를 거쳐 실린다. 그래서 `--setting-sources`나 SDK `settingSources`에서 `project`를 빼면 실리지 않는다. `--bare`는 그중 command와 agent를 건너뛴다(같은 절, [agent-sdk/claude-code-features](https://code.claude.com/docs/en/agent-sdk/claude-code-features)).
- 같은 이름의 skill이 enterprise · personal · project 또는 앞서 더한 추가 폴더에 있으면, 추가 폴더의 skill은 `/<prefix>:<skill-name>`으로 불린다(v2.1.309 이상). 추가 폴더끼리는 먼저 더한 쪽이 이긴다([skills](https://code.claude.com/docs/en/skills) 「Run a same-named skill from an added directory」「Resolve skills that share a name」).
- live 반영: 추가 폴더의 `.claude/skills/`는 감시되어 세션 안에서 바뀐다. `.claude/commands/`와 `.claude/agents/`는 감시하지 않으므로 다시 띄워야 한다([skills](https://code.claude.com/docs/en/skills) 「Edit a skill during a session」).
- 대화형 터미널에서는 trust가 없는 폴더를 `--add-dir`로 넣으면 trust를 묻는다(v2.1.326 이상). 추가 폴더 agent 파일의 inline `mcpServers`는 그 폴더가 trusted일 때만 실린다. `-p`와 SDK에서는 trust 대화상자가 뜨지 않는다([permissions](https://code.claude.com/docs/en/permissions) 「Working directories」「What runs before you trust a folder」).

**그 밖의 길**

| 길 | 싣는 것 | 메모 | 출처 |
| --- | --- | --- | --- |
| `--plugin-dir <dir>` (반복 가능), `CLAUDE_CODE_PLUGIN_DIRS`, SDK `plugins` | plugin의 `skills/`, `commands/`, `agents/`, `hooks/hooks.json`, `.mcp.json` | 제자리에서 읽는다. skill은 `/plugin-name:skill-name`으로 namespace가 붙어 다른 skill과 겹치지 않는다. **plugin 루트의 `CLAUDE.md`는 context에 실리지 않는다.** component 경로가 plugin 폴더 밖이면(symlink 포함) 거절된다. plugin subagent는 `hooks`, `mcpServers`, `permissionMode` frontmatter를 무시한다. `plugin.json`의 `skills`·`agents`·`mcpServers` 키로 기본 폴더 대신 다른 하위 경로를 가리킬 수 있다(예: `.claude/skills`) | [cli-reference](https://code.claude.com/docs/en/cli-reference), [env-vars](https://code.claude.com/docs/en/env-vars), [plugins-reference](https://code.claude.com/docs/en/plugins-reference), [plugins/loading](https://code.claude.com/docs/en/plugins/loading) 「Paths that escape the plugin directory」, [sub-agents](https://code.claude.com/docs/en/sub-agents) |
| skill 폴더를 plugin으로 | `.claude/skills/<name>/.claude-plugin/plugin.json`이 있으면 `<name>@skills-dir` plugin으로 실린다 | project 쪽은 trust가 필요하다 | [skills](https://code.claude.com/docs/en/skills) 「Choose where skills load」 |
| `--mcp-config <file-or-json>` (+ `--strict-mcp-config`) | MCP 서버 | strict면 `.mcp.json`, `~/.claude.json`, plugin, connector를 모두 버린다. **같은 이름이 `.mcp.json`에도 있을 때 어느 쪽이 이기는지는 문서에 없다** | [cli-reference](https://code.claude.com/docs/en/cli-reference), [mcp](https://code.claude.com/docs/en/mcp) |
| `--agents <json>` (`-p`에서는 JSON 파일 경로도 받음, v2.1.281 이상) | subagent 정의 | 우선순위 2위로 project `.claude/agents`를 이긴다 | [sub-agents](https://code.claude.com/docs/en/sub-agents) |
| `--settings <file-or-json>`, SDK `settings` | permission 규칙, sandbox, env, `pluginConfigs` 등 | managed 바로 아래 layer다. 목록은 합쳐진다. `/path` 규칙은 그 파일이 있는 폴더를 기준으로 푼다 | [settings](https://code.claude.com/docs/en/settings), [permissions](https://code.claude.com/docs/en/permissions) 「Where a pattern anchors」 |
| `--append-system-prompt(-file)`, SDK `systemPrompt: {type:'preset', preset:'claude_code', append}` | 지시문 글 | `CLAUDE.md`와 따로 system prompt 끝에 붙는다 | [cli-reference](https://code.claude.com/docs/en/cli-reference), [agent-sdk/typescript](https://code.claude.com/docs/en/agent-sdk/typescript) |
| 상위 폴더에 두기 | `CLAUDE.md`, `.claude/rules` | `CLAUDE.md`는 cwd의 모든 상위 폴더에서 실린다. skill과 subagent는 **저장소(worktree) 루트에서 멈추므로** 상위 폴더에 두어도 실리지 않는다 | [memory](https://code.claude.com/docs/en/memory), [skills](https://code.claude.com/docs/en/skills), [sub-agents](https://code.claude.com/docs/en/sub-agents) |
| symlink | personal · project skill 폴더 항목, `.claude/rules` | skill symlink는 따라간다. cwd 밖을 가리키는 rules symlink는 external import로 쳐서 승인이 필요하다. 비대화형에서는 이미 승인했어야 실린다(AGENTS.md 표 기준이고, CLAUDE.md import는 확인 못 함) | [skills](https://code.claude.com/docs/en/skills), [memory](https://code.claude.com/docs/en/memory) |
| `CLAUDE_CONFIG_DIR` | `~/.claude` 전체를 옮긴다 | 인증 저장소도 함께 옮겨 가는지는 확인하지 못했다 | [env-vars](https://code.claude.com/docs/en/env-vars) |

### 3. 읽기는 되고 쓰기는 안 되게

- **읽기.** working directory와 추가 폴더 안은 묻지 않고 읽는다. 그 밖은 Manual 모드에서 묻는다([permissions](https://code.claude.com/docs/en/permissions) 「Permission system」).
- **built-in 도구 막기: `Edit` deny 규칙.**
  - `Edit(//abs/path/**)`처럼 쓴다. 맨 앞 `//`가 절대 경로다. `/path`는 settings source를 기준으로 푼다.
  - `Edit` 규칙은 파일을 고치는 built-in 도구 전부에 걸린다. `Write(...)` 규칙은 경로와 맞춰 보지 않으므로 `Edit`으로 써야 한다.
  - deny가 ask와 allow보다 먼저 평가된다. 어느 layer의 deny든 다른 layer의 allow가 풀지 못한다.
  - SDK `disallowedTools`의 scoped 규칙은 `bypassPermissions`를 포함한 모든 모드에서 막는다.
  - 출처: [permissions](https://code.claude.com/docs/en/permissions) 「Read and Edit」「How path patterns match」「Manage permissions」「Settings precedence」, [agent-sdk/typescript](https://code.claude.com/docs/en/agent-sdk/typescript) `disallowedTools`.
- **함정 1: `--add-dir` 폴더의 편집.**
  - `acceptEdits` 모드는 working directory와 `additionalDirectories` 안의 편집을 자동 승인한다([permissions](https://code.claude.com/docs/en/permissions) 「Permission modes」).
  - sandbox도 `--add-dir`, `/add-dir`, `permissions.additionalDirectories`로 넣은 폴더에 기본으로 쓰기를 허용한다([settings-reference](https://code.claude.com/docs/en/settings-reference) `sandbox.filesystem`).
  - 그래서 읽기 전용 프로젝트를 add-dir로 넣는다면 deny 규칙이 반드시 함께 가야 한다.
- **sandbox(Bash · PowerShell · Monitor와 그 자식 프로세스).**
  - `Edit` allow·deny 규칙은 `sandbox.filesystem.allowWrite`·`denyWrite`에 합쳐진다. `Read` deny는 `denyRead`에 합쳐진다. 그래서 `Edit(//proj/**)` deny 하나가 OS 수준의 쓰기 금지로도 이어진다([sandbox-reference](https://code.claude.com/docs/en/sandbox-reference) 「Permission rules that change sandbox access」, [settings-reference](https://code.claude.com/docs/en/settings-reference) `sandbox.filesystem.denyWrite`).
  - macOS · Linux · WSL2에서 동작한다. sandbox는 기본으로 꺼져 있다([sandboxing](https://code.claude.com/docs/en/sandboxing)).
- **함정 2: 한계.**
  - sandbox가 꺼져 있으면 deny 규칙은 Claude Code가 분석할 수 있는 Bash 명령(`cat`, `sed`, `tee`, 리다이렉션 …)에만 걸린다. 파일을 스스로 여는 스크립트는 비켜 간다([permissions](https://code.claude.com/docs/en/permissions) 「Read and Edit」 경고).
  - sandbox가 켜져 있어도 비켜 가는 길이 있다. sandbox 밖 재시도는 `sandbox.allowUnsandboxedCommands: false`로 끈다. `excludedCommands`, `!` 명령, hooks, 로컬 MCP 서버는 sandbox 밖에서 돈다. sandbox가 뜨지 않을 때 그대로 진행하는 것은 `sandbox.failIfUnavailable: true`로 막는다. 문서는 sandbox가 「security boundary가 아니다」라고 적는다([sandbox-reference](https://code.claude.com/docs/en/sandbox-reference) 「What runs outside the sandbox」, [sandbox-setup](https://code.claude.com/docs/en/sandbox-setup) 「Turn off unsandboxed retries」「Require a working sandbox」).
- **반대 방향의 잠금.**
  - `permissions.blockWritesOutsideWorkingDirectories: true`(v2.1.314 이상)를 켜면, Write · Edit · NotebookEdit가 working directory 밖에는 `bypassPermissions`에서도 쓰지 않는다. shell, MCP, hooks는 막지 않는다.
  - `blockReadsOutsideWorkingDirectories`도 있다.
  - 읽기 전용 프로젝트를 add-dir로 넣지 않고 이 키로 잠그면, 그 프로젝트를 읽을 때마다 묻거나 `Read(//…)` allow 규칙이 필요하다. 그 프로젝트의 skill · agent도 실리지 않는다.
  - 출처: [permissions](https://code.claude.com/docs/en/permissions) 「Block file-tool reads and writes outside the working directories」.
- **worktree 격리.** `--worktree`나 `EnterWorktree`로 격리된 세션은 main checkout을 향한 편집과 cwd를 막는다. 하지만 `cp`나 리다이렉션은 막지 못한다고 문서가 적는다([worktrees](https://code.claude.com/docs/en/worktrees) 「How Claude Code enforces isolation」).

### 4. 비대화형(`-p` · SDK)과 trust

`-p`와 SDK 세션에는 trust 대화상자가 없다. 그래서 다음처럼 갈린다([permissions](https://code.claude.com/docs/en/permissions) 「What runs before you trust a folder」, [mcp](https://code.claude.com/docs/en/mcp) 「Project scope」).

| 저장소가 주는 것 | `-p` · SDK, trust 안 된 폴더 |
| --- | --- |
| 저장소의 hooks, `env` | 쓴다 |
| `.mcp.json` 서버 | 묻지 않고 붙인다. SDK는 `settingSources`에 `project`가 있을 때만 |
| project settings의 `permissions.allow` · `additionalDirectories` | 쓰지 않는다 |
| subagent frontmatter의 hooks · inline `mcpServers` | 쓰지 않는다. 추가 폴더의 것도 같다 |

손으로 trust를 줄 수 있다. `~/.claude.json`의 `projects["<repo root>"].hasTrustDialogAccepted = true`가 그 키다. worktree는 main checkout의 루트를 키로 쓴다.

---

## Codex

### 1. 어디서 찾나

| 종류 | 찾는 곳 | 출처 |
| --- | --- | --- |
| 지시문 `AGENTS.md` | (1) `CODEX_HOME`(기본 `~/.codex`)의 `AGENTS.override.md`, 없으면 `AGENTS.md`. 비어 있지 않은 첫 파일 하나만. (2) project root부터 cwd까지 내려오며 폴더마다 `AGENTS.override.md` → `AGENTS.md` → `project_doc_fallback_filenames` 순으로 **하나만** 고른다. (3) root부터 이어 붙이므로 cwd에 가까운 것이 뒤에 온다. 합계 `project_doc_max_bytes`(기본 32 KiB)를 넘으면 그만 싣는다. project root를 넘어 위로 가지 않는다. **cwd 아래의 `AGENTS.md`는 싣지 않는다.** project가 untrusted면 project 지시문을 싣지 않는다. `CLAUDE.md`는 fallback 이름에 넣어야 읽는다 | [guides/agents-md](https://developers.openai.com/codex/guides/agents-md), [`agents_md.rs` L1-18, L68-76](https://github.com/openai/codex/blob/6837a0f91427b6e31a8b360befacdab0552bbc36/codex-rs/core/src/agents_md.rs#L1-L76) |
| project root | 기본은 `.git`이 있는 가장 가까운 상위 폴더다. `project_root_markers`로 바꾼다. `[]`면 cwd가 root다. **이 키는 project layer(`.codex/config.toml`)에서는 무시된다.** user · profile · system · CLI(`-c`) layer에서만 읽는다 | [config-advanced](https://developers.openai.com/codex/config-advanced) 「Project root detection」, [`agents_md.rs` L218-239](https://github.com/openai/codex/blob/6837a0f91427b6e31a8b360befacdab0552bbc36/codex-rs/core/src/agents_md.rs#L218-L239) |
| skill | REPO: cwd에서 저장소 루트까지 각 폴더의 `.agents/skills`, 그리고 project config layer 폴더의 `skills`(`.codex/skills`). USER: `~/.agents/skills`, `$CODEX_HOME/skills`(deprecated). ADMIN: `/etc/codex/skills`. SYSTEM: 번들. 그 밖에 plugin skill root와 app-server extra root(USER scope)가 있다. **이름이 겹쳐도 합치지 않고 둘 다 뜬다.** symlink는 따라간다. 변경은 자동으로 알아챈다 | [skills](https://developers.openai.com/codex/skills) 「Where Codex loads local skills」, [`ext/skills/src/host_roots.rs` L61-125, L128-185, L193-260](https://github.com/openai/codex/blob/6837a0f91427b6e31a8b360befacdab0552bbc36/codex-rs/ext/skills/src/host_roots.rs#L61-L260) |
| MCP 서버 | config.toml layer의 `[mcp_servers.<id>]`: user `~/.codex/config.toml`, project `.codex/config.toml`(trusted만), profile, `-c` | [mcp](https://developers.openai.com/codex/mcp), [config-basic](https://developers.openai.com/codex/config-basic) 「Configuration precedence」 |
| config 우선순위 | CLI 플래그 · `-c` > project `.codex/config.toml`(root에서 cwd로, 가까운 것이 이김, trusted만) > `--profile` 파일 > user > cloud-managed > system `/etc/codex/config.toml` > 기본값. 같은 이름의 MCP 서버는 layer 사이에서 필드 단위로 deep-merge된다(codex-acp 소스 주석 「Prevents Codex from deep-merging incompatible field types」로 미루어 본 것. Codex 문서에는 없다) | [config-basic](https://developers.openai.com/codex/config-basic), [codex-acp `CodexAcpClient.ts` L1398-1401](https://github.com/agentclientprotocol/codex-acp/blob/56c0e719d02c86999245c9c1a7ebff36a926ad47/src/CodexAcpClient.ts#L1398-L1401) |
| subagent(custom agent) | `~/.codex/agents/*.toml`, `.codex/agents/*.toml`(config layer마다 그 폴더의 `agents/`), 또는 `[agents.<name>]`의 `config_file`. layer를 낮은 것부터 높은 것으로 읽고, 같은 이름이면 **높은 layer(cwd에 가까운 project)가 이기며** 빠진 필드만 낮은 쪽에서 채운다. custom agent는 sandbox · approval · `mcp_servers`를 바꾸지 못하고 부모 것을 물려받는다 | [subagents](https://developers.openai.com/codex/subagents) 「Custom agents」, [`agent-roles/src/loader.rs` L23-115](https://github.com/openai/codex/blob/6837a0f91427b6e31a8b360befacdab0552bbc36/codex-rs/agent-roles/src/loader.rs#L23-L115) |
| command | custom prompt(`~/.codex/prompts/*.md`, `/prompts:<name>`)는 **deprecated**이고 user 폴더에만 있다. 공유할 것은 skill로 하라고 한다 | [learn.chatgpt.com custom-prompts](https://learn.chatgpt.com/docs/custom-prompts.md) |
| hooks · rules | `~/.codex/hooks.json` · config.toml, `<repo>/.codex/hooks.json` · config.toml(trusted만). execpolicy `.rules`도 user · project | [config-advanced](https://developers.openai.com/codex/config-advanced) 「Hooks」 |
| trust | `projects."<path>".trust_level`. untrusted면 project `.codex/` layer 전부(config, hooks, rules)를 건너뛴다 | [config-reference](https://developers.openai.com/codex/config-reference), [config-basic](https://developers.openai.com/codex/config-basic) |

### 2. cwd 밖 폴더의 설정을 싣는 길

| 길 | 싣는 것 | 메모 | 출처 |
| --- | --- | --- | --- |
| `--add-dir <DIR>` (TUI · `exec`) | **쓰기 가능한 root만** | 「Additional directories that should be writable alongside the primary workspace」라고 적혀 있다. 그 폴더의 `AGENTS.md`, skill, `.codex`는 싣지 않는다. 소스에서 workspace roots = `[cwd] + add-dir + sandbox_workspace_write.writable_roots`다. `read-only`이면 TUI가 「Ignoring --add-dir」 경고를 낸다 | `codex --help`(0.162.1), [`config/mod.rs` L4043-4058](https://github.com/openai/codex/blob/6837a0f91427b6e31a8b360befacdab0552bbc36/codex-rs/core/src/config/mod.rs#L4043-L4058), [`tui/src/additional_dirs.rs` L35-44](https://github.com/openai/codex/blob/6837a0f91427b6e31a8b360befacdab0552bbc36/codex-rs/tui/src/additional_dirs.rs#L35-L44) |
| `-c` / `--config key=value` | 아무 config 키 | 가장 높은 layer다. 예: `mcp_servers.<id>.*`, `developer_instructions`, `model_instructions_file`(built-in 지시문을 **갈아 끼움**), `project_doc_fallback_filenames`, `project_root_markers`, `agents.<name>.config_file`, `skills.config`(켜고 끄기만, root 추가는 못 함). 프로젝트 config보다 높으므로 같은 키면 프로젝트를 이긴다 | [config-advanced](https://developers.openai.com/codex/config-advanced) 「One-off overrides from the CLI」, [config-reference](https://developers.openai.com/codex/config-reference) |
| `--profile <name>` | `$CODEX_HOME/<name>.config.toml` layer | user 위, project 아래다(0.134.0 이후 형식) | [config-advanced](https://developers.openai.com/codex/config-advanced) 「Profiles」 |
| `CODEX_HOME` | 집 전체: `AGENTS.md`, config.toml, `agents/`, `skills/`, prompts, 인증, 기록 | 작업공간마다 home을 만들면 「global」 layer를 갈아 끼울 수 있다. 문서 예: `CODEX_HOME=$(pwd)/.codex codex exec …`. `--ignore-user-config`는 config.toml만 빼고 인증은 `CODEX_HOME`에서 그대로 읽는다 | [guides/agents-md](https://developers.openai.com/codex/guides/agents-md), `codex exec --help` |
| `codex exec` / Codex SDK(TS) | 위와 같다 | TS SDK는 `codex exec`를 띄우는 wrapper다: `workingDirectory`→`--cd`, `additionalDirectories`→`--add-dir`, `config`→`--config`, `sandboxMode`→`--sandbox` | [sdk/typescript/src/exec.ts L23-45, L124-140](https://github.com/openai/codex/blob/6837a0f91427b6e31a8b360befacdab0552bbc36/sdk/typescript/src/exec.ts#L23-L140) |
| app-server `thread/start` | `cwd`, `sandbox`, `config`(키 맵), `baseInstructions`, `developerInstructions`. experimental로 `runtimeWorkspaceRoots`, `permissions`(profile id), `environments`, `selectedCapabilityRoots`(「hosting platform이 고른 capability root」라는 설명뿐이고 쓰임새는 확인 못 함). 응답의 `instructionSources`가 실제로 실린 지시문 파일 경로를 알려 준다 | experimental은 `capabilities.experimentalApi = true`가 필요하다 | [app-server-protocol/…/v2/thread.rs L90-175, L210-225](https://github.com/openai/codex/blob/6837a0f91427b6e31a8b360befacdab0552bbc36/codex-rs/app-server-protocol/src/protocol/v2/thread.rs#L90-L225), [app-server](https://developers.openai.com/codex/app-server) |
| app-server `skills/extraRoots/set` | 더할 skill root 목록. USER scope로 실린다 | **app-server 전체**에 걸리고 부를 때마다 목록을 갈아 끼운다. 문서는 `skills/list`의 `perCwdExtraUserRoots`를 설명하지만, 그 필드는 소스(main)에 없다 | [protocol common.rs L1034](https://github.com/openai/codex/blob/6837a0f91427b6e31a8b360befacdab0552bbc36/codex-rs/app-server-protocol/src/protocol/common.rs#L1034), [catalog_processor.rs L639-656](https://github.com/openai/codex/blob/6837a0f91427b6e31a8b360befacdab0552bbc36/codex-rs/app-server/src/request_processors/catalog_processor.rs#L639-L656), [app-server](https://developers.openai.com/codex/app-server) 「skills/list」 |
| `project_root_markers` 바꾸기 | `AGENTS.md`와 `.agents/skills` 탐색의 위쪽 끝 | 예: `-c 'project_root_markers=[".atelier-scope"]'`. 그러면 cwd(worktree)에서 그 표식이 있는 작업공간 루트까지 올라가며 싣는다. **실측하지 않았다.** trust 판정과 git 관련 기능에 미치는 영향도 모른다 | [config-advanced](https://developers.openai.com/codex/config-advanced), [`agents_md.rs` L226-239](https://github.com/openai/codex/blob/6837a0f91427b6e31a8b360befacdab0552bbc36/codex-rs/core/src/agents_md.rs#L226-L239) |

### 3. 읽기는 되고 쓰기는 안 되게

- **sandbox 모드.**
  - `read-only`: 파일을 고치거나 명령을 돌리려면 승인이 필요하다.
  - `workspace-write`: workspace 안에서 고치고 명령을 돌린다.
  - `danger-full-access`: sandbox를 끈다.
  - macOS는 Seatbelt(`sandbox-exec`)를 쓴다. 출처: [concepts/sandboxing](https://developers.openai.com/codex/concepts/sandboxing), [agent-approvals-security](https://developers.openai.com/codex/agent-approvals-security).
- **읽기는 기본으로 막지 않는다.** 그래서 읽기 전용 프로젝트를 따로 넘길 필요가 없다. 쓰기 가능한 root에 넣지 않으면 쓰기가 막힌다.
- **쓰기 가능한 root 안에서도 막힌 곳.** `.git`, `.agents`, `.codex`, `.aws`는 재귀적으로 읽기 전용이다. `.git`이 포인터 파일이면 가리키는 git 폴더도 그렇다. 그래서 worktree에서 `git commit`을 하려면 git 자리를 따로 열어 주거나 승인을 받아야 한다([agent-approvals-security](https://developers.openai.com/codex/agent-approvals-security) 「Protected paths in writable roots」).
- **파일 편집(`apply_patch`).**
  - 고칠 경로가 모두 쓰기 가능한 root 안이면 자동 승인이다.
  - 아니면 `approval_policy`가 `never`일 때 거절하고, `on-request`일 때 사람에게 묻는다([`core/src/safety.rs` L67-125](https://github.com/openai/codex/blob/6837a0f91427b6e31a8b360befacdab0552bbc36/codex-rs/core/src/safety.rs#L67-L125)).
  - 그래서 Claude의 「Edit 규칙은 걸리는데 Bash는 비켜 간다」 같은 틈은 OS sandbox가 막는다.
  - 다만 `on-request`에서는 모델이 sandbox 밖 실행(escalation)을 요청할 수 있다. 승인자가 사람이든 auto-review든, 허락하면 그 명령은 경계를 넘는다.
  - MCP 서버, connector, 승인된 escalation은 sandbox가 다루지 않는다([learn.chatgpt.com permissions](https://learn.chatgpt.com/docs/permissions.md) 「What profiles control」).
- **permission profile(beta).**
  - `default_permissions = "<name>"`과 `[permissions.<name>.filesystem]`로 경로마다 `read` · `write` · `deny`를 준다. `:workspace_roots`, `:minimal`, `:tmpdir`, 절대 경로, `~/` 경로를 쓸 수 있다.
  - 더 구체적인 경로가 이긴다. 같은 경로면 `deny` > `write` > `read`다.
  - 옛 `sandbox_mode` · `--sandbox`와 함께 쓸 수 없다. 둘 중 하나라도 보이면 옛 설정을 쓴다.
  - 출처: [learn.chatgpt.com permissions](https://learn.chatgpt.com/docs/permissions.md).
  - 소스 시험에 따르면 `:read-only` profile에서는 `--add-dir` root도 읽기 전용으로 남는다([`permission_profile_tests.rs` L877-908](https://github.com/openai/codex/blob/6837a0f91427b6e31a8b360befacdab0552bbc36/codex-rs/core/src/config/permission_profile_tests.rs#L877-L908)).
  - **확인 못 함**: 「workspace root인 폴더 하나에만 `read`를 주는」 profile이 `:workspace_roots` `"." = "write"`를 정말 이기는지. 같은 경로로 치면 `write`가 이긴다.
- **subagent는 부모의 sandbox와 승인을 그대로 물려받는다.** custom agent 파일로 별도의 읽기 전용 sandbox를 만들 수 없다([subagents](https://developers.openai.com/codex/subagents) 「Approvals and sandbox controls」).

---

## ACP adapter를 거칠 때

### ACP 표준이 주는 것

- **`additionalDirectories`.** `session/new` 등에서 쓰고, 2026-06-01에 stable이 됐다.
  - 명세는 agent가 cwd에서 하던 discovery(지시문, skill, 설정)를 「각 추가 root에도 적용해야 한다(SHOULD)」고 적는다.
  - 그러나 폴더 이름 규약(`.agents/`, `skills/`)과 **root별 read/write 권한은 정의하지 않는다.** 실제 접근은 sandbox · 승인 · OS 권한이 정한다.
  - 출처: [additional-directories RFD L65, L85-90, L210, L239-241](https://github.com/agentclientprotocol/agent-client-protocol/blob/6cfd016aa671d049c7ae35a0354f09b68168050c/docs/rfds/additional-directories.mdx), [announcement](https://github.com/agentclientprotocol/agent-client-protocol/blob/6cfd016aa671d049c7ae35a0354f09b68168050c/docs/announcements/additional-directories-stabilized.mdx).
- **`systemPrompt`.** session setup에서 쓰고, 2026-11-06에 stable이 됐다. `append`가 기본이고, `mode.override`는 agent가 광고할 때만 된다([updates.mdx L62-72](https://github.com/agentclientprotocol/agent-client-protocol/blob/6cfd016aa671d049c7ae35a0354f09b68168050c/docs/updates.mdx#L62-L72)).
- **그 밖.** `cwd`와 `mcpServers`가 있다. Agent Skills 전용 타입은 ACP v2용 RFD 단계다(`docs/rfds/agent-skills.mdx`).

### claude-agent-acp (0.117.1)

- **설정 원천.** `settingSources: ["user", "project", "local"]`이 기본이다. 뒤에 펼치는 `_meta.claudeCode.options`가 이것을 덮을 수 있다([`src/v1/acp-agent.ts` L11062-11092](https://github.com/agentclientprotocol/claude-agent-acp/blob/c0afbf7fe8d93a6b4524edda5cfa130e009d5a1f/src/v1/acp-agent.ts#L11062-L11092)).
- **추가 폴더.** ACP `additionalDirectories`(없으면 옛 `_meta.additionalRoots`)에 `_meta.claudeCode.options.additionalDirectories`를 합쳐 SDK `additionalDirectories`로 넘긴다. 곧 `--add-dir`이다. 그래서 추가 폴더의 skill · command · agent가 실린다([L10970-10978, L11283-11288](https://github.com/agentclientprotocol/claude-agent-acp/blob/c0afbf7fe8d93a6b4524edda5cfa130e009d5a1f/src/v1/acp-agent.ts#L10970-L11288)).
- **추가 폴더의 `CLAUDE.md`.** env가 필요하다. adapter는 `process.env`에 `_meta.claudeCode.options.env`를 얹어 넘기므로, adapter 프로세스 env나 `_meta`로 `CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD=1`을 줄 수 있다(같은 파일 L11015-11020).
- **ACP가 쥐는 것.** `cwd`, `includePartialMessages`, `permissionMode`, `canUseTool`, executable은 adapter가 정한다.
- **합쳐지는 것.** `mcpServers`, `hooks`, `disallowedTools`는 adapter 값과 합쳐진다.
- **그대로 넘어가는 것.** 나머지 SDK `Options`는 그대로 간다: `plugins`, `agents`, `settings`, `strictMcpConfig`, `sandbox`, `systemPrompt`, `extraArgs`(합쳐짐) …([`src/new-session-meta.ts` L12-41](https://github.com/agentclientprotocol/claude-agent-acp/blob/c0afbf7fe8d93a6b4524edda5cfa130e009d5a1f/src/new-session-meta.ts#L12-L41)).
- **`systemPrompt`.** ACP `systemPrompt`의 `append`는 `claude_code` preset 뒤에 붙고, `override`는 preset을 갈아 끼운다. 어느 쪽이든 `CLAUDE.md` 로딩은 그대로다([`src/client-system-prompt.ts` L1-15](https://github.com/agentclientprotocol/claude-agent-acp/blob/c0afbf7fe8d93a6b4524edda5cfa130e009d5a1f/src/client-system-prompt.ts#L1-L15)).
- **잃는 것.** 기능은 거의 잃지 않는다. 다만 표준 밖의 것은 모두 이 adapter 전용 `_meta`에 기대야 한다. permission prompt는 `canUseTool`에서 ACP `session/request_permission`으로 넘어간다.

### codex-acp (2.14.1)

- **구조.** adapter 프로세스 하나가 Codex app-server 하나를 띄워 세션들을 나른다([`src/index.ts` L89-90](https://github.com/agentclientprotocol/codex-acp/blob/56c0e719d02c86999245c9c1a7ebff36a926ad47/src/index.ts#L89-L90)).
- **`additionalDirectories`가 하는 일 셋.**
  - (a) `sandbox_workspace_write.writable_roots`에 더한다([`CodexAcpClient.ts` L2140-2159](https://github.com/agentclientprotocol/codex-acp/blob/56c0e719d02c86999245c9c1a7ebff36a926ad47/src/CodexAcpClient.ts#L2140-L2159)). permission profile 모드에서는 `runtimeWorkspaceRoots`에 넣는다([docs/permission-profiles.md](https://github.com/agentclientprotocol/codex-acp/blob/56c0e719d02c86999245c9c1a7ebff36a926ad47/docs/permission-profiles.md)).
  - (b) 각 폴더의 `<dir>/.agents/skills`를 `skills/extraRoots/set`으로 등록한다([L1523-1537](https://github.com/agentclientprotocol/codex-acp/blob/56c0e719d02c86999245c9c1a7ebff36a926ad47/src/CodexAcpClient.ts#L1523-L1537)). 이 목록은 app-server 전체에 걸리고, 세션의 추가 폴더가 바뀔 때마다 갈아 끼워진다. 그래서 한 adapter 프로세스 안의 세션들이 서로 다른 추가 폴더를 쓰면 마지막 것이 남는다. 소스에서 미루어 본 것이고 실측하지 않았다.
  - (c) 기록된 trust가 없는 cwd와 추가 폴더를 그 세션 동안 trusted로 둔다. read-only 모드에서도 그렇다([docs/session-options.md L26](https://github.com/agentclientprotocol/codex-acp/blob/56c0e719d02c86999245c9c1a7ebff36a926ad47/docs/session-options.md)).
- **추가 폴더의 `AGENTS.md`는 실리지 않는다.** Codex에 그런 기능이 없다.
- **MCP.** ACP `mcpServers` 가운데 Codex의 실효 설정(user · project · `CODEX_CONFIG`)에 이미 있는 이름은 건너뛰고 `skippedMcpServers`로 알린다. `DISABLE_MCP_CONFIG_FILTERING=true`면 걸러내지 않는다([L1365-1420, L2007-2009](https://github.com/agentclientprotocol/codex-acp/blob/56c0e719d02c86999245c9c1a7ebff36a926ad47/src/CodexAcpClient.ts#L1365-L2009)).
- **`systemPrompt`.** `append`만 받아 `developerInstructions`로 넘긴다. `override`는 invalid params다([`src/ClientSystemPrompt.ts` L14-16](https://github.com/agentclientprotocol/codex-acp/blob/56c0e719d02c86999245c9c1a7ebff36a926ad47/src/ClientSystemPrompt.ts#L14-L16)).
- **프로세스 env.**
  - `CODEX_CONFIG`(JSON)는 세션 config에 합쳐진다. 세션마다가 아니라 프로세스 전체에 걸린다.
  - `INITIAL_AGENT_MODE`는 `read-only`, `workspace-write`, `agent`, `agent-full-access`, `permission-profile:<id>` 가운데 하나다.
  - `CODEX_PATH`로 쓸 codex 바이너리를 정한다.
  - 출처: [README.md L80-90](https://github.com/agentclientprotocol/codex-acp/blob/56c0e719d02c86999245c9c1a7ebff36a926ad47/README.md).
- **잃는 것.**
  - 「설정은 싣고 쓰기는 막는」 추가 폴더를 표현할 수 없다. `read-only` 모드와 `:read-only` profile은 예외지만, 그러면 worktree도 못 고친다.
  - 세션마다 `-c`, `--profile`, `CODEX_HOME`을 다르게 줄 수 없다. 프로세스 env를 바꾸려면 adapter 프로세스를 세션마다 띄워야 한다.
  - app-server의 experimental 필드(`selectedCapabilityRoots` 등)는 adapter가 노출하지 않는다.

---

## v1이 쓰던 방식

- **Claude(자체 변환기 `claude-translator`).** `session/new`를 받으면 아래처럼 띄웠다(`git show v1-final:crates/atelier-acp/src/translator/machine.rs` L292-380).

  ```
  claude -p --input-format stream-json --output-format stream-json --verbose --include-partial-messages
         --permission-prompt-tool stdio --settings '{"useAutoModeDuringPlan":false}'
         --session-id <id> | --resume <id>
         [--add-dir <dir>]… [--permission-mode <m>] [--model <m>] [--effort <e>]
         [--mcp-config <json>] [--allowedTools mcp__<name>,…]
  ```

  - **system prompt는 건드리지 않았다.** 예전에 쓰던 `--tools`, `--disallowedTools`, `--append-system-prompt-file`(meta `instructionsFile`)은 지웠다. 이 플래그들이 다시 나오지 않는지 시험이 지킨다(`translator/machine/tests.rs` L676-682). 자리 안내는 첫 말의 머리말이 했다.
  - **`--mcp-config`에는 앱의 Thread 도구 서버만 넣었다.** `--strict-mcp-config`는 주지 않았다. 사용자의 MCP와 connector는 claude가 스스로 붙였다(`translator/mcp_flags.rs`).
  - **`--setting-sources`와 `CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD`는 쓰지 않았다**(`git grep` 결과 없음). 그래서 추가 폴더의 skill · command · agent는 실렸고 `CLAUDE.md`는 실리지 않았다.
  - **추가 폴더는 「읽는 범위」의 프로젝트 전부와 spec 폴더였다.** 「Claude의 함께 여는 폴더는 읽을 수 있게만 한다」. 고칠 수 있는 자리(worktree, spec 폴더, Thread `work/`)는 앱의 판정 `gate.rs`가 `--permission-prompt-tool stdio` 요청을 받아 갈랐다. Claude 자체의 deny 규칙과 sandbox는 쓰지 않았다(`host/thread.rs` L1268-1316, `host/thread/gate.rs` L1-20).
- **Codex(codex-acp).**
  - codex-acp를 인자 없이 띄우고 `CODEX_PATH`로 사용자의 `codex`를 줬다. `session/new`에는 ACP 표준 값(`cwd`, `additionalDirectories`, `mcpServers: []`)만 보냈고 `_meta`는 없었다. 모드 · 모델 · 생각 깊이는 연 뒤에 넣었다(`host.rs` L986-998, `runtime.rs` L683-693).
  - 시험한 판은 codex-acp 2.2.2와 codex 0.162.1이다(`discovery.rs` L55-72).
  - **추가 폴더는 쓰기용만 넘겼다.** spec 폴더와 worktree마다의 git 자리 넷(`.git/worktrees/<이름>`, 본 저장소의 `objects` · `refs` · `logs`)이다. 이유는 둘이다. `.git`은 쓰기 가능한 root 안에서도 읽기 전용이고, 이것이 없으면 `index.lock` 때문에 커밋이 실패한다. **읽는 범위는 넘기지 않았다.** 「읽기에는 필요 없고 머리말이 알린다」(`host/thread.rs` L1268-1280, `atelier-core/src/git.rs` L90-97).
- **v1의 「읽기 전용」(`host/thread/read_only.rs`)은 파일시스템이 아니다.** 보관된 Work에 이은 Thread를 말하는 것이다. 이번 질문과는 다른 것이다.

---

## 비교표

| 항목 | Claude Code | Codex |
| --- | --- | --- |
| 지시문 | `CLAUDE.md`류를 managed → user → cwd의 **모든 상위 폴더** → cwd 순으로 이어 붙인다(겹침 규칙 없음). 하위 폴더 것은 만질 때 실린다. `AGENTS.md`는 `CLAUDE.md`가 없을 때만이고 설정으로 바꿀 수 있다. `--add-dir` 폴더의 `CLAUDE.md`는 env가 있을 때만, `AGENTS.md`는 아예 실리지 않는다. 그 밖에 `--append-system-prompt(-file)`, SDK `systemPrompt.append` | `CODEX_HOME` 하나 + project root에서 cwd까지 폴더마다 하나(`override` > `AGENTS.md` > fallback). 하위 폴더와 add-dir은 실리지 않는다. 그 밖에 `developer_instructions`(`-c`, app-server `developerInstructions`), `model_instructions_file`(갈아 끼움) |
| skill | enterprise > personal > project(cwd에서 저장소 루트까지) > add-dir(겹치면 `/<prefix>:name`) · nested. plugin은 `/plugin:name`. add-dir의 skill은 live reload | `.agents/skills`(cwd에서 저장소 루트까지), `.codex/skills`, `~/.agents/skills`, `/etc/codex/skills`, plugin, app-server extra root. **겹쳐도 합치지 않고 둘 다 뜬다.** add-dir은 보지 않는다 |
| MCP | local > project `.mcp.json` > user > plugin > connector(이름으로 통째). `--mcp-config`로 싣는다(프로젝트와의 우선순위는 문서에 없음). `--strict-mcp-config`. add-dir의 `.mcp.json`은 실리지 않는다 | config layer의 `mcp_servers`(CLI `-c` > project > profile > user …, 필드 단위 deep-merge로 보임). add-dir은 보지 않는다 |
| subagent · command | agent: managed > `--agents` > project > user > plugin, add-dir의 `.claude/agents`도 실린다(프로젝트와의 우선순위는 문서에 없음). command: add-dir도 실리고 겹치면 프로젝트가 이긴다 | custom agent: `.codex/agents/*.toml` · `~/.codex/agents/` · `agents.<name>.config_file`, 높은 layer가 이긴다. command: custom prompt는 deprecated(user만) |
| 추가 폴더 | `--add-dir`: 파일 접근 + skill · command · agent(+ env가 있으면 `CLAUDE.md`). sandbox 쓰기도 허용. `permissions.additionalDirectories`는 접근만. 그 밖에 `--plugin-dir`, `--settings`, `--agents` | `--add-dir`: **쓰기 root만**, 설정은 싣지 않는다. 그 밖에 `-c`, `--profile`, `CODEX_HOME`, app-server `config` · `skills/extraRoots/set` |
| 읽기 전용 강제 | 파일 도구: `Edit(//path/**)` deny(모든 모드), 또는 `blockWritesOutsideWorkingDirectories`. shell: sandbox를 켜고 deny 규칙을 `denyWrite`로 합침, `allowUnsandboxedCommands:false`. add-dir은 기본이 쓰기 가능이라 deny가 꼭 필요하다. sandbox가 꺼져 있으면 Bash 스크립트가 비켜 간다 | 쓰기 root에 넣지 않으면 OS sandbox(Seatbelt)와 `apply_patch` 판정이 막는다. 읽기는 기본으로 열려 있다. permission profile로 경로마다 `read`/`deny`. escalation 승인 · MCP는 예외 |
| ACP를 거치면 | claude-agent-acp: 표준 `additionalDirectories` → `--add-dir`, `systemPrompt` append/override. 나머지는 `_meta.claudeCode.options`로 대부분 그대로 | codex-acp: `additionalDirectories` → 쓰기 root + `.agents/skills` extra root + 세션 trust. `systemPrompt`는 append만(→ `developerInstructions`). ACP MCP는 기존 이름에 밀린다. 세션별 `-c`는 못 하고 `CODEX_CONFIG`는 프로세스 전체 |

---

## #680 결정에 주는 함의

결정이 아니라 사실에서 나오는 선택지와 그 대가를 적는다.

### 둘이 다르다는 사실부터

- **Claude Code에는 「추가 폴더 = 설정 root」에 가까운 길이 있다.**
  - 추가 폴더의 skill · command · agent가 실리고, env를 켜면 `CLAUDE.md`도 실린다.
  - 이름이 겹치면 프로젝트(cwd 쪽) skill · command가 이긴다. 그러니 **group folder를 add-dir로, 프로젝트를 cwd로** 두면 「프로젝트가 이긴다」가 skill과 command에서는 문서대로 맞는다.
  - subagent와 MCP에서는 문서가 규칙을 말하지 않는다.
- **Codex에는 그런 길이 없다.**
  - cwd 사슬 밖의 지시문은 `developer_instructions` 같은 「글」로 넣어야 한다.
  - skill은 extra root(app-server)나 `CODEX_HOME`으로 넣어야 한다.
  - config(MCP · agent)는 `-c`, profile, `CODEX_HOME`으로 넣어야 하는데, `-c`는 프로젝트보다 높은 layer라 「프로젝트가 이긴다」를 깨뜨린다.
  - 한편 skill은 이름이 겹쳐도 둘 다 뜨므로 「이긴다」는 개념 자체가 없다.

### 싣는 방식의 선택지

1. **추가 폴더로 넘기기**(group folder와 다른 프로젝트를 `--add-dir` / ACP `additionalDirectories`로).
   - Claude: skill · command · agent는 그대로 되고, `CLAUDE.md`는 `CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD=1`이 필요하다. `AGENTS.md`만 쓰는 group folder는 실리지 않는다. `.mcp.json`은 실리지 않으므로 `--mcp-config` 등으로 따로 넘겨야 한다.
   - Codex: 실리는 것은 codex-acp 경유의 `.agents/skills`뿐이고 지시문과 config는 실리지 않는다. 게다가 그 폴더가 쓰기 가능해진다.
   - 그러니 Codex에서는 이 방식 하나로 끝나지 않는다.
2. **작업공간 루트에 읽기 전용 사본 두기**(회사 앱 방식). 사본은 symlink일 수도, 생성한 폴더일 수도 있다.
   - Claude
     - cwd를 작업공간 루트로 두면 루트의 `CLAUDE.md` · `.claude/skills` · `.claude/agents` · `.mcp.json`이 「project」 설정이 된다.
     - 그러면 프로젝트(하위 폴더나 add-dir) 쪽 설정이 오히려 밀린다. nested skill은 루트 skill과 함께 실리고 `/name`은 루트 쪽을 부르며, add-dir skill은 prefix로 밀린다.
     - cwd를 프로젝트 worktree로 두고 사본을 그 **상위 폴더**에 두면 상위의 `CLAUDE.md`는 먼저 실린다. 그래서 「가까운 것이 뒤에」가 된다. 하지만 skill과 agent는 worktree 루트에서 탐색을 멈추므로 실리지 않는다.
   - Codex
     - 사본을 상위 폴더에 두어도 `AGENTS.md` 탐색이 project root(`.git`)에서 멈춘다.
     - `project_root_markers`를 user · CLI layer에서 작업공간 루트의 표식으로 바꾸면 `AGENTS.md`(root에서 cwd 순, 프로젝트가 뒤), `.agents/skills`, `.codex/config.toml` layer(가까운 것이 이김)가 한 사슬로 실릴 **가능성**이 있다. 실측이 필요하다.
   - 사본 방식의 대가: group folder를 고치면 사본에 반영되는 길(symlink 또는 재생성)이 필요하다. cwd 밖을 가리키는 symlink는 Claude에서 external import 승인에 걸릴 수 있다.
3. **설정 파일과 플래그를 생성해 넘기기**(데몬이 scope의 설정을 읽어 합친 결과를 넘김).
   - Claude: `--mcp-config <생성한 json>`(프로젝트에 있는 이름은 데몬이 빼서 「프로젝트가 이긴다」를 지킴), `--agents <json 파일>`, `--append-system-prompt-file <group 지시문>`, `--settings <생성한 json>`(deny 규칙, sandbox). `--agents`는 project `.claude/agents`보다 우선순위가 높으므로, 겹치는 이름은 데몬이 빼야 한다.
   - Codex: `-c mcp_servers.*`, `-c agents.<name>.config_file=…`, `-c developer_instructions=…`, 또는 작업공간마다 생성한 `CODEX_HOME`(AGENTS.md · config.toml · agents/ · skills/). `-c`는 프로젝트를 이기므로 겹치는 이름은 데몬이 빼야 한다. `CODEX_HOME`은 인증 · 기록까지 옮기므로 그 처리가 따로 든다.
   - codex-acp를 쓰면 세션마다 `-c`를 줄 수 없다. `CODEX_CONFIG`는 프로세스 env다. 그래서 세션마다 adapter를 띄우거나, app-server를 직접 붙어(`thread/start`의 `config` · `developerInstructions`) 다뤄야 한다.
   - ACP 표준 `systemPrompt`(append)로 group 지시문을 넣는 길은 두 adapter에서 모두 된다.
4. **plugin으로 포장하기**(Claude만).
   - group folder를 `--plugin-dir` · `CLAUDE_CODE_PLUGIN_DIRS` · SDK `plugins`로 싣는다.
   - skill · agent · MCP · hooks가 namespace째 실려 이름이 아예 겹치지 않는다. 「프로젝트가 이긴다」 대신 「둘 다 있다」가 된다.
   - 지시문(`CLAUDE.md`)은 plugin으로 실리지 않는다.
   - group folder의 구조(`.claude/skills`)를 그대로 쓰려면 `plugin.json`의 경로 키로 가리켜야 한다. 그 경로는 plugin 폴더 밖으로 나갈 수 없다.

### 읽기 전용 강제의 선택지

- **Claude.**
  - (a) 읽기 전용 프로젝트를 add-dir로 넣고(설정이 실림), `--settings`나 `disallowedTools`로 `Edit(//<proj>/**)` deny를 준다. sandbox를 켜고 `allowUnsandboxedCommands: false`, `failIfUnavailable: true`를 준다.
  - (b) add-dir에 넣지 않고 `blockWritesOutsideWorkingDirectories`와 `Read(//<proj>/**)` allow를 준다. 이 경우 그 프로젝트의 설정은 실리지 않는다.
  - (c) v1처럼 앱의 permission 판정(`canUseTool` / `--permission-prompt-tool`)이 편집 경로를 가른다. 이것도 Bash로 쓰는 것은 sandbox 없이는 막지 못한다.
- **Codex.**
  - (a) 쓰기 root를 worktree(와 git 자리)로만 한다. 읽기 전용 프로젝트는 넘기지 않아도 읽힌다. 다만 그 프로젝트의 설정은 다른 길(위 2 · 3)로 넣어야 한다.
  - (b) permission profile로 경로마다 `read`를 준다(beta, 실측 필요).
  - codex-acp의 `additionalDirectories`는 쓰기를 열기 때문에 읽기 전용 프로젝트에는 쓸 수 없다.
- **공통.** MCP 서버와 hooks는 둘 다 sandbox 밖에서 돈다. 승인된 escalation(Codex)과 unsandboxed 재시도(Claude)도 경계를 넘는다.

### group folder를 고치면 바로 반영되는가

- **Claude.**
  - add-dir · personal · project의 `.claude/skills`는 세션 안에서 바로 반영된다.
  - add-dir의 command와 agent는 다시 띄워야 한다.
  - plugin은 `/reload-plugins`가 필요하다.
  - `CLAUDE.md`는 시작할 때 실린다. 세션 도중에 다시 읽는지는 확인하지 못했다.
- **Codex.**
  - skill은 자동으로 알아챈다(app-server는 `skills/changed`를 알린다).
  - `AGENTS.md`와 config는 세션(run)을 시작할 때 다시 짓는다.
- **생성 방식(3)은** 데몬이 다시 생성하고 세션을 다시 이어야 반영된다.

### project scope와 group scope가 같은가

- **project scope는 둘 다 「cwd = 그 프로젝트(worktree)」면 끝난다.** 추가로 싣는 것이 없다.
  - 단 Claude는 linked worktree에서 worktree 루트에 `.claude/skills`가 없으면 main checkout의 skill을 읽는다.
  - Codex는 worktree의 `.git`이 포인터 파일이라 git 자리를 쓰기 root로 열어야 커밋이 된다(v1의 해법).
- **group scope는 위 선택지 가운데 하나가 더 든다.** 「cwd를 무엇으로 두나」(프로젝트 하나 / 작업공간 루트)가 선택지 2와 맞물린다.

### 확인하지 못한 것(실측 · spike 후보)

- Claude
  - `--mcp-config`와 project `.mcp.json`이 같은 이름일 때 어느 쪽이 이기나.
  - add-dir의 `.claude/agents`와 project `.claude/agents`가 같은 이름일 때 어느 쪽이 이기나.
  - add-dir `CLAUDE.md`가 프로젝트 `CLAUDE.md`의 앞에 실리나, 뒤에 실리나.
  - `-p` · SDK에서 cwd 밖 `@import`와 rules symlink가 승인 없이 실리나.
  - `CLAUDE_CONFIG_DIR`이 인증까지 옮기나.
  - `.mcp.json`을 상위 폴더에서도 찾나.
- Codex
  - `project_root_markers`를 작업공간 표식으로 바꿨을 때 `AGENTS.md`, `.agents/skills`, `.codex` layer, trust, git 기능이 어떻게 되나.
  - 「workspace root 하나에 `read`」 permission profile이 `:workspace_roots` write를 이기나.
  - `skills/extraRoots/set`과 `thread/start`의 experimental 필드가 0.162.1에도 있나.
  - 작업공간별 `CODEX_HOME`에서 인증(keyring)이 어떻게 되나.
- codex-acp
  - 한 프로세스의 여러 세션이 서로 다른 추가 폴더를 쓸 때 skill extra root가 서로를 덮나.

---

## 출처

Claude Code / Agent SDK 문서(2026-12-13에 받음, Claude Code 2.1.346 시점):
- https://code.claude.com/docs/en/memory
- https://code.claude.com/docs/en/skills
- https://code.claude.com/docs/en/permissions
- https://code.claude.com/docs/en/sub-agents
- https://code.claude.com/docs/en/mcp
- https://code.claude.com/docs/en/settings
- https://code.claude.com/docs/en/settings-reference
- https://code.claude.com/docs/en/sandboxing
- https://code.claude.com/docs/en/sandbox-reference
- https://code.claude.com/docs/en/sandbox-setup
- https://code.claude.com/docs/en/cli-reference
- https://code.claude.com/docs/en/headless
- https://code.claude.com/docs/en/env-vars
- https://code.claude.com/docs/en/plugins-reference
- https://code.claude.com/docs/en/plugins/loading
- https://code.claude.com/docs/en/worktrees
- https://code.claude.com/docs/en/agent-sdk/typescript
- https://code.claude.com/docs/en/agent-sdk/claude-code-features
- 로컬 `claude --help` (2.1.346)

Codex 문서(2026-12-13에 받음):
- https://developers.openai.com/codex/guides/agents-md
- https://developers.openai.com/codex/skills
- https://developers.openai.com/codex/config-basic
- https://developers.openai.com/codex/config-advanced
- https://developers.openai.com/codex/config-reference
- https://developers.openai.com/codex/mcp
- https://developers.openai.com/codex/subagents
- https://developers.openai.com/codex/concepts/sandboxing
- https://developers.openai.com/codex/agent-approvals-security
- https://developers.openai.com/codex/app-server
- https://learn.chatgpt.com/docs/permissions.md
- https://learn.chatgpt.com/docs/custom-prompts.md
- 로컬 `codex --help`, `codex exec --help` (0.162.1)

소스(커밋 고정):
- openai/codex `6837a0f9`:
  - `codex-rs/core/src/agents_md.rs`
  - `codex-rs/ext/skills/src/host_roots.rs`
  - `codex-rs/agent-roles/src/loader.rs`
  - `codex-rs/core/src/safety.rs`
  - `codex-rs/core/src/config/mod.rs`
  - `codex-rs/core/src/config/permission_profile_tests.rs`
  - `codex-rs/tui/src/additional_dirs.rs`
  - `codex-rs/app-server-protocol/src/protocol/v2/thread.rs`
  - `codex-rs/app-server-protocol/src/protocol/v2/plugin.rs`
  - `codex-rs/app-server-protocol/src/protocol/common.rs`
  - `codex-rs/app-server/src/request_processors/catalog_processor.rs`
  - `sdk/typescript/src/exec.ts`
- agentclientprotocol/claude-agent-acp `c0afbf7f`:
  - `src/v1/acp-agent.ts`
  - `src/new-session-meta.ts`
  - `src/client-system-prompt.ts`
- agentclientprotocol/codex-acp `56c0e719`:
  - `src/CodexAcpClient.ts`
  - `src/ClientSystemPrompt.ts`
  - `src/index.ts`
  - `README.md`
  - `docs/permission-profiles.md`
  - `docs/session-options.md`
- agentclientprotocol/agent-client-protocol `6cfd016a`:
  - `docs/rfds/additional-directories.mdx`
  - `docs/announcements/additional-directories-stabilized.mdx`
  - `docs/updates.mdx`
  - `docs/rfds/agent-skills.mdx`
- Atelier `v1-final`(`2cc654f9`), 모두 `crates/atelier-acp/src/` 아래:
  - `translator/machine.rs`
  - `translator/mcp_flags.rs`
  - `translator/machine/tests.rs`
  - `runtime.rs`
  - `host.rs`
  - `host/thread.rs`
  - `host/thread/gate.rs`
  - `discovery.rs`
  - 그리고 `crates/atelier-core/src/git.rs`
