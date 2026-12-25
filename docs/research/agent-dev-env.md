# agent 개발 환경 사례: Paseo · GitHub Copilot app · Linear · Grok Build · Pickle

조사를 부른 것: v2 지도 [#663](https://github.com/Broco98/atelier/issues/663)과, owner가 설명한 목표 흐름(프로젝트 등록 → 작업공간 → 메인 agent와 리드 agent → worker → 완료 검사와 리뷰). 조사일: 2026-12-25.

이 문서는 사실과 선택지만 적는다. 결정은 owner가 내린다. 목표 흐름 가운데 메인 agent, dashboard, worker 지휘, 완료 검사는 owner의 바람이고 아직 정해진 것이 아니다.

앞선 조사 [agent-orchestration-ux.md](https://github.com/Broco98/atelier/blob/research/agent-orchestration-ux/docs/research/agent-orchestration-ux.md)가 Grok Bot, Muse, Claude Duet, Orca, Claude Code Projects를 다뤘다. 여기서는 되풀이하지 않고 「앞선 조사」로 가리킨다.

## 용어

아틀리에 용어는 `GLOSSARY.md`(`dd821824`)를 따른다. 다른 제품의 개념은 그 제품의 영어 이름 그대로 둔다. Paseo의 project · workspace, Copilot과 Grok Build의 Project는 아틀리에의 프로젝트 · 작업공간과 다른 것이다.

목표 흐름의 말과 GLOSSARY의 말이 어긋난다. 이 문서는 아래처럼 쓴다.

| 목표 흐름의 말 | GLOSSARY | 이 문서에서 |
| --- | --- | --- |
| 메인 agent (앱에 하나) | 해당하는 말이 없다. home에는 home agent가 여럿 있을 수 있고, 「오케스트레이터」는 피할 말이다 | **앱 전체 agent** (임시로 붙인 이름) |
| 리드 agent (작업공간마다 하나) | **main agent**. 「lead」는 피할 말이다 | main agent |
| worker | **sub agent**. 「worker」는 피할 말이다 | sub agent |

「main agent」가 두 곳에서 다른 뜻으로 쓰이고 있다. 앱 전체 agent를 두기로 한다면 GLOSSARY부터 고쳐야 한다.

문장 끝의 **(추론)** 은 원본에 적힌 말이 아니라 이 조사에서 끌어낸 판단이라는 표시다. 「문서에 없다」는 읽은 원본에서 찾지 못했다는 뜻이고, 기능이 없다는 뜻은 아니다.

## 읽은 원본

| 대상 | 원본 | 판 · 날짜 |
| --- | --- | --- |
| Paseo | [`getpaseo/paseo`](https://github.com/getpaseo/paseo/tree/b8b48e60638421b916a61b023f2435a413d8ca2b)의 `docs/`, `public-docs/`(paseo.sh/docs의 원본), `skills/`, `packages/`. issue · PR · discussion | commit `b8b48e60`(2026-12-25). 최신 release 0.22.4(2026-12-22). Apache-2.0 |
| GitHub Copilot app | [GitHub Docs](https://docs.github.com/en/copilot/how-tos/github-copilot-app/working-with-projects), [정식 공개 글](https://github.blog/changelog/2026-06-17-github-copilot-app-generally-available/), [preview 확대 글](https://github.blog/changelog/2026-06-02-expanded-technical-preview-availability-for-the-github-copilot-app/), [앱 changelog](https://github.com/github/app/blob/de4f5d66eddef8d65eb4969ca0444d28fca5cc49/changelog.md) | 앱 1.8.0(2026-12-18 commit). 문서는 2026-12-25에 읽음 |
| Linear | [developers](https://linear.app/developers/agent-interaction), [docs](https://linear.app/docs/workbench), [changelog](https://linear.app/changelog), 공식 글(linear.app/now) | changelog 2026-12-17까지. 문서는 2026-12-25에 읽음 |
| Grok Build | [docs.grok.com/build](https://docs.grok.com/build/overview), [grok.com의 changelog](https://grok.com/product/build/changelog) | Terminal UI 2.0.13(2026-12-05), Desktop 3.35(2026-12-16). 2026-12-25에 읽음 |
| Pickle | [개인정보 보호 글](https://pickle.com/how-your-pickle-protects-your-privacy), [개인정보 처리방침](https://pickle.com/ko/privacy-policy), [도움말](https://pickle.com/help), [App Store](https://apps.apple.com/kr/app/id6795790129) | 앱 1.1.25(2026-12-23). 2026-12-25에 읽음. 사건 보도는 언론만 있어 따로 표시했다 |

아무것도 설치하거나 실행하지 않았다. 로그인도 하지 않았다. 화면 설명은 문서와 소스의 글에 기댄다. `x.ai/build/changelog`는 접근이 막혀(403) 읽지 못했고, grok.com의 changelog로 대신했다. pickle.com은 JavaScript로만 그려지는 사이트라, 사이트가 공개로 내려 주는 script에서 글을 꺼내 읽었다.

### 이름과 출시 상태

- **GitHub Copilot app은 정식 출시됐다.** 2026-06-17에 macOS · Windows · Linux로 나왔다([글](https://github.blog/changelog/2026-06-17-github-copilot-app-generally-available/)). technical preview라고 적힌 글은 그 전 것이다([06-02](https://github.blog/changelog/2026-06-02-expanded-technical-preview-availability-for-the-github-copilot-app/)). 다만 앱 안의 **Projects는 아직 public preview**다([문서](https://docs.github.com/en/copilot/how-tos/github-copilot-app/working-with-projects)).
- **「그록빌더」는 Grok Build로 보았다.** 이름이 정확히 「Grok Builder」인 공식 제품은 찾지 못했다. grok.com 대화 안에서 앱을 만드는 「Build Mode」가 따로 있는데, 검색 결과로만 보았고 이 조사의 대상이 아니다.
- **Linear는 이제 이슈 관리 도구에 머물지 않는다.** 자체 agent, coding agent를 돌리는 Workbench(beta), PR 리뷰 화면, Review Agent가 있다([changelog](https://linear.app/changelog)).

---

## 요약

1. **목표 흐름과 가장 닮은 것은 Grok Build의 Projects다.** 사람은 coordinator와 대화하고, coordinator는 코드를 쓰지 않고 나눠 맡긴 뒤 결과를 가져온다([문서](https://docs.grok.com/build/agents-window/agent/projects)). 다만 앱에 하나가 아니라 Project마다 하나이고, cloud에서 돌며, 쓰기 금지를 무엇이 강제하는지는 문서에 없다.
2. **local 코드를 다루는 지휘자의 쓰기를 제품이 막는다고 밝힌 곳은 없다.** Paseo는 agent와 terminal의 쓰기 권한을 따로 나누지 않는다. daemon이 지킬 수 없는 경계를 있는 척하게 된다는 이유다([permissions.md](https://github.com/getpaseo/paseo/blob/b8b48e60638421b916a61b023f2435a413d8ca2b/docs/permissions.md#L77)). Grok Build의 Plan mode도 편집 도구만 막고 shell은 막지 않는다([문서](https://docs.grok.com/build/features/plan-mode)). 가장 단단한 것은 Grok Build의 **Ask mode**다. 편집, 삭제, shell을 거절하고 자동 승인으로도 풀리지 않는다. 읽기, MCP 도구, subagent 띄우기는 된다([문서](https://docs.grok.com/build/modes-and-commands)). 다만 이것을 Projects의 coordinator에 쓴다는 말은 없다.
3. **막으려면 shell과 편집 도구를 아예 주지 않는 길이 가장 분명하다 (추론).** Linear는 제약을 prompt보다 도구 설계에 넣는 편이 효과적이었다고 적고, 자기 agent에게 SDK · CLI · GraphQL을 열어 주지 않았다([글](https://linear.app/now/how-we-built-linear-agent)). 구현은 따로 도는 coding session에 맡긴다([문서](https://linear.app/docs/linear-agent)).
4. **띄우기, 알림, 권한 전달은 Paseo에 이미 다 있다.** agent가 workspace와 agent를 만들고, 끝남 · 실패 · 권한 요청을 부모가 알림으로 받고, 부모가 자식의 권한 요청에 답할 수 있다([orchestration.md](https://github.com/getpaseo/paseo/blob/b8b48e60638421b916a61b023f2435a413d8ca2b/public-docs/orchestration.md), [agent-lifecycle.md](https://github.com/getpaseo/paseo/blob/b8b48e60638421b916a61b023f2435a413d8ca2b/docs/agent-lifecycle.md)).
5. **증거를 설계와 자동으로 대조하는 완료 검사는 다섯 어디에도 없다.** 가까운 것은 Grok Build의 `/goal`(목표 기준 자체 점검)과 Linear의 Review Agent(이슈 맥락과 사용자 기준으로 PR 검사)다. acceptance criteria를 데이터로 가진 제품도 찾지 못했다. Paseo의 handoff skill에 항목이 있지만 prompt 글이다.
6. **Paseo는 worker/verifier loop를 뺐다.** 저장 방식을 옮기면서 함께 옮기지 않고 없앴다([#3053](https://github.com/getpaseo/paseo/pull/3053)). loop가 나빴다는 말은 없다. 지금 Paseo에서 검증은 다른 agent에게 부탁하는 일이다.
7. **repo 여럿에 같은 branch를 두는 작업공간은 이 다섯에서 드물다.** Paseo는 workspace 하나가 directory 하나이고, 여러 checkout을 묶는 구상은 일정 없는 설계 기록([#4943](https://github.com/getpaseo/paseo/issues/4943))으로만 있다. Copilot은 repo마다 session을 띄워 조율한다. Grok Build의 cloud agent는 한 환경에 repo를 여럿 둘 수 있다. 앞선 조사의 Orca가 아틀리에와 가장 가깝다.
8. **진행 상황은 「상태별 묶음」으로 모인다.** Copilot의 Project Overview는 Needs input / Open / Working / Done, Grok Build의 dashboard는 Needs input / Working / Idle / Inactive / Completed / Failed다. Paseo는 중앙 dashboard를 두지 않고, 필요하면 SDK로 따로 만들 수 있다고 적는다([product.md](https://github.com/getpaseo/paseo/blob/b8b48e60638421b916a61b023f2435a413d8ca2b/docs/product.md#L71)).
9. **리뷰 화면은 Linear가 가장 멀리 갔다.** diff를 파일 순서가 아니라 핵심 변경부터 장으로 묶어 읽게 하는 Guide가 있다([문서](https://linear.app/docs/reviews)).
10. **memory는 세 모양이다.** 모두가 읽고 쓰는 파일 묶음(Grok Build), 출처를 달고 쓸 때 다시 확인하는 사실(Copilot Memory), 사람이 읽고 고치는 기억(Pickle). Paseo에는 memory가 없다.
11. **Pickle이 주는 교훈은 승인 범위다.** 결제와 예약만 승인 대상으로 두면 「전화 걸기」 같은 바깥 접촉이 빠진다. 언론이 전한 호텔 전화 사건이 그런 경우다.

## 비교표

| | Paseo | Copilot app | Linear | Grok Build | Pickle |
| --- | --- | --- | --- | --- | --- |
| A. 사람이 말하는 상대 | 아무 agent. 고정된 지휘자 없음 | session, 또는 Project의 조율 대화 | Linear Agent, Workbench의 coding agent | Project의 coordinator. 다른 agent에게도 직접 말할 수 있음 | agent 하나 |
| 지휘자의 쓰기 금지 | core에 없음. OpenCode 설정이나 sandbox로 직접 구성 | 문서에 없다 | 자체 agent에 낮은 수준의 도구를 주지 않음 | 역할로 적혀 있음. 강제 방법은 문서에 없다 | 해당 없음 |
| B. 격리 단위 | workspace = directory 하나. worktree 선택 | session마다 worktree 또는 현재 checkout, cloud | session마다 branch. cloud 환경은 주 repo 하나 | Project는 cloud, 따로 local worktree | 해당 없음 |
| 여러 repo | 없음(설계 기록만) | Project가 repo별 session을 조율 | 한 session에 여럿은 문서에 없다 | cloud agent 환경에 여럿, repo마다 PR | 해당 없음 |
| C. 상태 보기 | sidebar, 알림. dashboard 없음 | Project Overview, My work | Workbench, Inbox, session 상태 | dashboard, Project의 task board | 실시간 보기와 끝난 뒤 요약 |
| D. spec | prompt로 넘김 | plan 승인, Library의 파일 | 이슈와 Documents | plan 승인, Project store | 해당 없음 |
| acceptance criteria | skill 글의 항목 | 문서에 없다 | 전용 칸을 찾지 못함 | `/goal`의 목표 글 | 해당 없음 |
| E. 완료 검사 | 없음. 다른 agent에게 부탁 | `/review`, rubber duck, CI | Review Agent, CI | `/goal` 자체 점검, Agent Review, Bugbot | 없음 |
| F. memory | 없음 | repo · 사용자 · project 단위 | 찾지 못함 | Project store와 개인 store | 대화에서 씀. 사람이 고침 |

---

## Paseo

daemon이 agent를 돌리고 데스크톱 · 모바일 · 웹 · CLI가 거기에 붙는 구조다([architecture.md](https://github.com/getpaseo/paseo/blob/b8b48e60638421b916a61b023f2435a413d8ca2b/docs/architecture.md)). 앱을 닫아도 daemon은 돈다. Claude Code, Codex, Copilot, OpenCode 등을 provider별 adapter로 붙이고, ACP는 공통 base class로 붙인다([providers.md](https://github.com/getpaseo/paseo/blob/b8b48e60638421b916a61b023f2435a413d8ca2b/docs/providers.md)). 구조와 목적이 아틀리에와 가장 가깝다.

### A. 사람이 말하는 상대와 agent의 층

- 사람은 workspace 안의 아무 agent에게나 말한다. 앱 전체를 맡는 정해진 agent는 없다.
- 어느 agent든 내장 도구로 지휘자가 된다. `create_workspace`, `create_agent`, `send_agent_prompt`, `respond_to_permission` 등이 있고 기본으로 켜져 있다([mcp.md](https://github.com/getpaseo/paseo/blob/b8b48e60638421b916a61b023f2435a413d8ca2b/public-docs/mcp.md), [도구 목록](https://github.com/getpaseo/paseo/blob/b8b48e60638421b916a61b023f2435a413d8ca2b/public-docs/reference/mcp.md)).
- 띄운 agent는 자식으로 기록된다. 사람은 자식을 열어 직접 말하거나 부모에게서 떼어 낼 수 있다([orchestration.md](https://github.com/getpaseo/paseo/blob/b8b48e60638421b916a61b023f2435a413d8ca2b/public-docs/orchestration.md)).
- 사용자가 정의하는 agent로 **agent profile**이 있다. provider, 모델, mode, system prompt, 언제 쓸지에 대한 메모를 담는다. 적용하면 값을 복사할 뿐, 나중에 profile을 고쳐도 이미 뜬 agent는 바뀌지 않는다([agent-profiles.md](https://github.com/getpaseo/paseo/blob/b8b48e60638421b916a61b023f2435a413d8ca2b/public-docs/agent-profiles.md)).

**쓰기를 막을 수 있나.** core에는 「쓰지 못하는 지휘자」가 없다. 쓸 수 있는 수단은 저마다 구멍이나 조건이 있다.

| 수단 | 막는 것 | 한계 |
| --- | --- | --- |
| `disabledTools` | Paseo 도구를 목록에서 뺀다 | shell이 있는 agent에게는 보안 경계가 아니라고 문서가 밝힌다([mcp.md](https://github.com/getpaseo/paseo/blob/b8b48e60638421b916a61b023f2435a413d8ca2b/public-docs/mcp.md#L81)) |
| provider의 권한 설정 | OpenCode 예시는 편집과 native subagent를 끄고 `bash`는 매번 묻는다 | 사람이 명령을 읽어야 한다. `git diff`도 옵션으로 파일을 쓸 수 있다고 경고한다([opencode.md](https://github.com/getpaseo/paseo/blob/b8b48e60638421b916a61b023f2435a413d8ca2b/public-docs/providers/opencode.md#L50-L58)) |
| `toolPolicy` | 미리 허락하지 않은 권한 요청을 자동으로 거절한다. 자식도 물려받는다 | provider가 묻는 일만 거른다([tool-policy.ts](https://github.com/getpaseo/paseo/blob/b8b48e60638421b916a61b023f2435a413d8ca2b/packages/server/src/server/agent/tool-policy.ts)) |
| skill의 문장 | 편집하지 말라고 적는다 | 부탁일 뿐이다([paseo-committee](https://github.com/getpaseo/paseo/blob/b8b48e60638421b916a61b023f2435a413d8ca2b/skills/paseo-committee/SKILL.md)) |
| plugin hook `agent.open.before` | agent 실행을 다른 명령으로 감쌀 수 있다([plugins.md](https://github.com/getpaseo/paseo/blob/b8b48e60638421b916a61b023f2435a413d8ca2b/public-docs/reference/plugins.md#L1503)) | OS sandbox로 감싸면 실제 강제가 된다 (추론). 직접 만들어야 한다 |

### B. 일의 시작과 격리

- workspace는 directory 하나이고, 정확히 하나의 project에 든다. 만들 때 project directory 그대로, 새 worktree, 기존 worktree 가운데 고른다([workspaces.md](https://github.com/getpaseo/paseo/blob/b8b48e60638421b916a61b023f2435a413d8ca2b/public-docs/workspaces.md), [worktrees.md](https://github.com/getpaseo/paseo/blob/b8b48e60638421b916a61b023f2435a413d8ca2b/public-docs/worktrees.md)).
- agent도 `create_workspace`로 만든다. 새 branch, 기존 branch, PR에서 시작할 수 있다. workspace 만들기와 agent 띄우기는 별개의 도구다.
- **여러 repo를 묶는 workspace는 없다.** 요청은 여러 번 올라왔다([#3254](https://github.com/getpaseo/paseo/discussions/3254), [#4980](https://github.com/getpaseo/paseo/discussions/4980), [#9190](https://github.com/getpaseo/paseo/discussions/9190)). 읽은 때까지 maintainer의 답은 보이지 않았다.
- maintainer의 설계 기록 [#4943](https://github.com/getpaseo/paseo/issues/4943)이 아틀리에에 바로 쓸모 있다. 일정에 오른 것은 아니라고 적혀 있다.
  - workspace와 directory를 1:1로 묶지 않고, 그 사이에 checkout 여러 개를 담는 **Backing**을 둔다.
  - repo가 여럿인 폴더라면 새 directory를 만들고 그 안에 repo마다 worktree를 하나씩 둔다. 아틀리에의 작업공간과 거의 같은 모양이다.
  - worktree 옆에 둔 기록 파일은 worktree와 함께 사라져서, 되살릴 때 base를 알 수 없었다. 그래서 기록은 따로 둔 registry에 남긴다.
  - 경로를 ID로 쓴 것은 실수였고, 뜻 없는 ID로 바꾼다.

### C. 진행과 「사람이 필요함」

- 상태는 우선순위가 있는 묶음이다. needs_input, failed, running, waiting, attention, done 순이다([agent-state-bucket.ts](https://github.com/getpaseo/paseo/blob/b8b48e60638421b916a61b023f2435a413d8ca2b/packages/protocol/src/agent-state-bucket.ts)).
- **waiting을 running과 나눈다.** 자기 턴은 끝났지만 자식이나 배경 일을 기다리는 상태다([running-indicators.md](https://github.com/getpaseo/paseo/blob/b8b48e60638421b916a61b023f2435a413d8ca2b/docs/running-indicators.md)). GLOSSARY의 working / needs you / idle에는 이 경우가 없다.
- 알림은 이유(끝남, 오류, 권한)를 달고 나간다([notifications.md](https://github.com/getpaseo/paseo/blob/b8b48e60638421b916a61b023f2435a413d8ca2b/docs/notifications.md)).
- 중앙 dashboard는 없다. 별도 client로 만들 수 있으니 앱의 기능일 필요는 없다는 입장이다([product.md](https://github.com/getpaseo/paseo/blob/b8b48e60638421b916a61b023f2435a413d8ca2b/docs/product.md#L71)).

### D. 설계가 구현자에게 가는 길

- 넘기는 것은 prompt다. 받는 agent는 앞의 대화를 모른다고 보고 쓴다.
- `/paseo-handoff` skill이 틀을 준다. 할 일, 맥락, 관련 파일, 지금 상태, 해 본 것, 결정, **acceptance criteria**, 제약이다([SKILL.md](https://github.com/getpaseo/paseo/blob/b8b48e60638421b916a61b023f2435a413d8ca2b/skills/paseo-handoff/SKILL.md)). daemon은 이 항목들을 모른다. 그래서 나중에 자동으로 대조할 데이터가 남지 않는다 (추론).

### E. 끝났을 때

- 부모는 자식을 기본으로 구독한다. 구독은 SQLite에 남아 daemon을 다시 켜도 이어진다([agent-lifecycle.md](https://github.com/getpaseo/paseo/blob/b8b48e60638421b916a61b023f2435a413d8ca2b/docs/agent-lifecycle.md)).
- 「finished」는 턴이 끝난 것만으로 나가지 않는다. 권한 대기, 배경 일, 대기 중인 메시지가 하나도 없어야 나간다([같은 문서](https://github.com/getpaseo/paseo/blob/b8b48e60638421b916a61b023f2435a413d8ca2b/docs/agent-lifecycle.md#L226-L236)).
- 알림에는 마지막 메시지나 오류가 잘린 채 실린다. 정해진 꼴의 결과는 아니다([notification.ts](https://github.com/getpaseo/paseo/blob/b8b48e60638421b916a61b023f2435a413d8ca2b/packages/server/src/server/agent/agent-subscriptions/internal/notification.ts)).
- **끝났다는 것이 됐다는 뜻은 아니다.** 검증 단계가 없고, 문서는 다른 agent에게 리뷰를 맡기는 방법을 보여 준다([orchestration.md](https://github.com/getpaseo/paseo/blob/b8b48e60638421b916a61b023f2435a413d8ca2b/public-docs/orchestration.md)).
- 사람은 diff에 줄 comment를 달아 agent에게 바로 보내고([#6455](https://github.com/getpaseo/paseo/pull/6455)), 앱에서 PR을 merge한다([#814](https://github.com/getpaseo/paseo/pull/814)). agent는 PR의 check와 comment를 구독해 깨어난다.
- 결과, 관문, 사람의 선택, 반복 상한을 가진 workflow engine이 [`packages/workflows`](https://github.com/getpaseo/paseo/tree/b8b48e60638421b916a61b023f2435a413d8ca2b/packages/workflows)에 있다. 저장소의 다른 곳에서 쓰는 코드는 찾지 못했다.

### F. 공유 설정, skill, memory

- agent profile, 덧붙일 system prompt, skill은 host 단위다. repo에는 `paseo.json`(setup, script, 서비스)과 provider의 지시문 파일이 있다([configuration.md](https://github.com/getpaseo/paseo/blob/b8b48e60638421b916a61b023f2435a413d8ca2b/public-docs/configuration.md)).
- project 단위로 설정을 나누는 저장소, 곧 home repo에 해당하는 것은 없다. memory 기능도 문서에서 찾지 못했다.
- plugin은 화면, panel, agent 도구, hook을 더할 수 있다. sandbox 없이 돈다([plugins.md](https://github.com/getpaseo/paseo/blob/b8b48e60638421b916a61b023f2435a413d8ca2b/public-docs/reference/plugins.md)).
- 자동화는 두 가지다. schedule은 돌 때마다 새 agent를 띄우고, heartbeat는 같은 대화를 깨운다([schedules.md](https://github.com/getpaseo/paseo/blob/b8b48e60638421b916a61b023f2435a413d8ca2b/public-docs/schedules.md)).

### G. 뺀 것과 되돌린 것

| 뺀 것 | 적힌 이유 |
| --- | --- |
| chat room과 worker/verifier loop([#3053](https://github.com/getpaseo/paseo/pull/3053), 2026-08-10) | 저장 방식 이전을 줄이려고 옮기지 않고 없앴다. 기능에 대한 평가는 없다 |
| `notifyOnFinish`([#13335](https://github.com/getpaseo/paseo/pull/13335)) | 재시작에도 남는 구독으로 바꿨다 |
| 전체 History 화면([#12583](https://github.com/getpaseo/paseo/pull/12583)) | sidebar의 Archived로 바꿨다 |
| main과 worktree를 나눠 보이는 sidebar([#4943](https://github.com/getpaseo/paseo/issues/4943)) | 써 보고 접었다. 되돌리지 않겠다고 적는다 |

전체 방향은 core를 작게 두고 특수한 workflow는 plugin으로 보내는 것이다([product.md](https://github.com/getpaseo/paseo/blob/b8b48e60638421b916a61b023f2435a413d8ca2b/docs/product.md)). archive가 저장하지 않은 일을 지우게 되면 막는다([#13413](https://github.com/getpaseo/paseo/pull/13413)).

### 목표 흐름에 비춰 보면

| 목표 흐름 | Paseo |
| --- | --- |
| 1. 프로젝트 = home repo + repo 여럿 | 없다. project는 directory나 repo 하나다 |
| 2. 작업공간과 worktree | repo 하나짜리는 있다. 여러 repo는 설계 기록뿐이다 |
| 2. 작업공간마다 정해진 main agent | 정해진 것은 없다. 아무 agent나 될 수 있다 |
| 3. 앱 전체 agent가 환경을 관리 | 도구는 있다. 앱에 하나라는 개념과 쓰기 금지는 없다 |
| 3. agent가 하는 일을 UI에서도 | 대체로 있다. 도구, 앱, CLI가 같은 daemon을 쓴다 |
| 4. dashboard | 없다. sidebar와 알림이 있다 |
| 4. spec 중심 설계, 시각 자료 | spec 객체는 없다 |
| 5. sub agent 지휘 | 있다 |
| 6. 끝나면 부모에게 알림 | 있다 |
| 6. 증거와 설계를 자동 대조 | 없다 |
| 6. 사람의 리뷰 | diff comment와 merge가 있다 |
| memory | 없다 |
| 사용자 정의 agent, 자동화 | 있다(profile, schedule, heartbeat, plugin) |

---

## GitHub Copilot app

### A. 사람이 말하는 상대와 agent의 층

- 두 갈래다. session을 바로 열거나, **Project**를 만들어 목표를 주고 Copilot이 session들을 조율하게 한다([문서](https://docs.github.com/en/copilot/how-tos/github-copilot-app/working-with-projects)). 내장 skill `/orchestrate`도 자식 session을 만들고 이끈다([skill 목록](https://docs.github.com/en/copilot/reference/github-copilot-app-reference/built-in-skills)).
- 사람은 Overview에서 session을 열어 대화, 변경, PR, plan을 보고 직접 방향을 준다.
- 조율하는 쪽이 파일을 못 쓴다는 말은 문서에 없다. 읽기 전용이 분명한 것은 다른 계열 모델로 비평하는 **rubber duck** agent다([문서](https://docs.github.com/en/copilot/concepts/agent-capabilities/choosing-and-delegating-agent-work/getting-a-second-opinion)).
- 부모와 자식 사이의 규칙이 changelog에 쌓여 있다([changelog](https://github.com/github/app/blob/de4f5d66eddef8d65eb4969ca0444d28fca5cc49/changelog.md)).
  - 1.0.10: 지휘자가 사람 대신 자식의 plan을 승인하거나 고칠 수 있다.
  - 1.2.0: 부모 session에서 허락한 것이 맡긴 session에도 통한다.
  - 1.3.0: 자식의 질문은 자식에 남는다. 부모에게 되풀이하지 않는다.
  - 1.1.23: 자식을 떼어 내면 감독이 끝났다고 부모에게 알린다.

### B. 일의 시작과 격리

- 새 session은 새 worktree나 현재 checkout에서, local이나 cloud로 시작한다. 이슈, PR, prompt가 출발점이다([문서](https://docs.github.com/en/copilot/how-tos/github-copilot-app/agent-sessions)).
- Project는 repo 여럿에 걸친다. 그러나 session은 repo마다 따로다. 여러 repo의 worktree를 같은 branch로 묶는 단위는 문서에 없다.
- repo의 `.github/github-app.yml`에 지시문과 script를 둔다. 바뀔 때마다 사용자가 보고 믿는다고 해야 쓰인다([문서](https://docs.github.com/en/copilot/reference/github-copilot-app-reference/repository-configuration)).

### C. 진행과 「사람이 필요함」

- Project의 **Overview**가 네 묶음으로 보여 준다. Needs input(결정, 리뷰, 권한), Open(PR이 열린 일), Working, Done이다([문서](https://docs.github.com/en/copilot/how-tos/github-copilot-app/working-with-projects)).
- 시작이나 재개에 실패한 session도 이유와 함께 Needs input에 든다(1.1.34). 행에는 지금 하는 todo나 마지막 답의 한 줄 요약이 보인다(1.1.31, [changelog](https://github.com/github/app/blob/de4f5d66eddef8d65eb4969ca0444d28fca5cc49/changelog.md)).
- **My work**는 이슈, PR, session을 한곳에 모은 화면이다([06-02 글](https://github.blog/changelog/2026-06-02-expanded-technical-preview-availability-for-the-github-copilot-app/)). changelog에는 1.3.0에도 나오지만, 지금 문서의 sidebar 목록에는 없다. 둘이 어긋난 까닭은 확인하지 못했다.

### D. 설계가 구현자에게 가는 길

- Plan mode에서 agent가 계획을 쓰고 사람이 승인하거나 고쳐 달라고 한다. mode와 도구 권한은 따로 고른다([문서](https://docs.github.com/en/copilot/how-tos/github-copilot-app/agent-sessions)).
- Project의 **Library**에 사람이 올린 자료와 agent가 만든 artifact가 함께 있다. 문서는 기능 spec을 올려 쓰는 예를 든다.
- **canvas**는 사람과 agent가 함께 쓰는 화면이다. plan, PR, terminal, browser 등이 있고 직접 만들 수도 있다([문서](https://docs.github.com/en/copilot/how-tos/github-copilot-app/working-with-canvas-extensions)). 대화 기록에 일이 묻히는 문제를 풀려고 만들었다고 한다([06-02 글](https://github.blog/changelog/2026-06-02-expanded-technical-preview-availability-for-the-github-copilot-app/)).
- acceptance criteria를 따로 담는 자리는 문서에 없다.

### E. 끝났을 때

- diff를 보고, `/review`나 rubber duck으로 검토하고, PR 화면에서 CI를 본다. 실패한 check는 agent에게 고치게 한다([문서](https://docs.github.com/en/copilot/how-tos/github-copilot-app/managing-issues-and-pull-requests)).
- 앱의 **Agent Merge**는 PR의 막힌 것을 풀고, GitHub이 허락하는 대로 merge한다([같은 문서](https://docs.github.com/en/copilot/how-tos/github-copilot-app/managing-issues-and-pull-requests)). cloud 쪽 기능은 merge할 준비까지만 하고, 사람의 리뷰를 대신하지 않는다고 적는다([문서](https://docs.github.com/en/copilot/how-tos/copilot-on-github/use-copilot-agents/get-pull-requests-ready-to-merge)). 마지막 문은 repo의 규칙이다.
- 결과를 spec과 자동으로 대조하는 단계는 찾지 못했다.

### F. 공유 설정, skill, memory

- 앱 지시문, repo 지시문, skill, MCP, plugin, custom agent를 Customize에서 다룬다([문서](https://docs.github.com/en/copilot/how-tos/github-copilot-app/customize-github-copilot-app)).
- memory가 세 층이다([문서](https://docs.github.com/en/copilot/concepts/prompting-and-context/copilot-memory)).
  - **repo 사실.** 근거 코드를 가리키는 인용이 붙는다. 쓸 때 지금 branch와 맞는지 agent가 다시 본다.
  - **사용자 선호.** 사용자가 한 말을 인용으로 남긴다.
  - **앱의 Project memory.** 앞의 둘과 별개로, 그 Project의 선호를 일 사이에 이어 준다.
- 문서는 기억을 늘 지켜지는 규칙으로 믿지 말고, 꼭 지킬 것은 지시문에 두라고 한다.
- 자동화 승인은 편의 기능이지 보안 장치가 아니라고 밝힌다([문서](https://docs.github.com/en/copilot/concepts/agent-capabilities/agent-powered-workflows-and-operations/about-automation-rationale-and-approvals)).

### G. 뺀 것과 되돌린 것

- 1.1.28에서 agent 대화 화면의 독립된 Changes tab을 없앴다. 자식의 diff는 Overview에서 본다. 이유는 적혀 있지 않다.
- 1.5.0에서 confetti를, 1.7.0에서 추천 prompt 카드를 없앴다. 이유는 적혀 있지 않다([changelog](https://github.com/github/app/blob/de4f5d66eddef8d65eb4969ca0444d28fca5cc49/changelog.md)).

---

## Linear

### A. 사람이 말하는 상대와 agent의 층

- 이슈의 담당자는 사람이고, agent에게는 **위임**한다. 책임은 사람에게 남는다([문서](https://linear.app/docs/assigning-issues), [원칙](https://linear.app/developers/aig)).
- 사람은 Linear Agent와 대화하거나, Workbench에서 coding agent를 cloud나 자기 Mac에서 돌린다([Workbench](https://linear.app/docs/workbench)).
- **Linear Agent를 가두는 방식이 앱 전체 agent에 참고가 된다**([글](https://linear.app/now/how-we-built-linear-agent)).
  - 제약을 prompt에 길게 적기보다 도구의 모양에 넣었다. 잘못된 행동을 하기 어렵게 만든다.
  - SDK와 코딩 환경, CLI, GraphQL을 여는 안을 검토하고 버렸다. 할 수 있는 일은 줄지만 실수의 범위도 준다.
  - 확인도 맥락을 본다. 이 대화에서 자기가 만든 것은 지울 수 있고, 원래 있던 이슈를 지우려면 묻는다.

### B. 일의 시작과 격리

- 이슈, 대화, 자동화, triage에서 시작한다. cloud 환경은 주 repo 하나를 가진다([문서](https://linear.app/docs/linear-cloud-coding-agent)). 한 session이 여러 repo를 고치는 방법은 문서에 없다.
- 어느 repo에서 할지 모를 때 쓰는 API가 있다. 후보 repo를 확신도와 함께 돌려주고, 애매하면 사람에게 묻게 한다([문서](https://linear.app/developers/agent-best-practices)).

### C. 진행과 「사람이 필요함」

- agent session의 상태는 pending, active, error, awaitingInput, complete, stale이다. **agent가 상태를 직접 정하지 않는다.** Linear가 마지막 활동을 보고 정한다([문서](https://linear.app/developers/agent-interaction)).
- 활동의 종류도 정해져 있다. thought, elicitation, action, response, error다. 시작하면 10초 안에 반응해야 하고, 30분 조용하면 stale이다.
- Inbox는 Priority와 Other로 나뉘고, 단축키로 넘기고 미룬다([문서](https://linear.app/docs/inbox)). Workbench에는 「주의가 필요할 때까지」 미루기가 있다.
- 빠른 느낌은 local database에서 온다. 화면 이동과 편집이 서버를 기다리지 않는다([글](https://linear.app/now/rebuilding-delta-sync-read-path)).

### D. 설계가 구현자에게 가는 길

- 이슈가 spec이다. agent는 이슈, 상위 이슈, project, comment, 팀 지침을 한 덩어리로 받는다([문서](https://linear.app/developers/agent-interaction)). 긴 글은 [Documents](https://linear.app/docs/documents)에 둔다.
- 원하는 결과, 범위, 제약을 이슈에 적으라고 권한다. acceptance criteria 전용 칸은 찾지 못했다.

### E. 끝났을 때

- agent는 test 결과, 화면 캡처나 녹화, 실행 중인 preview를 내놓는다([문서](https://linear.app/docs/linear-cloud-coding-agent)).
- **Reviews**([문서](https://linear.app/docs/reviews))
  - Guide가 변경을 장으로 묶는다. 핵심이 먼저고 따라온 변경이 뒤다. 볼 것이 적은 변경은 한데 모은다.
  - 위험도를 영역별로 보인다. 점수를 특정 commit에 묶을 수 있다.
  - comment를 어느 agent가 누구를 대신해 달았는지 보인다.
  - 승인과 merge가 GitHub에 반영된다.
- **Review Agent**([문서](https://linear.app/docs/review-agent))
  - 변경을 코드와 Linear의 맥락에 대어 본다. 사용자 기준과 repo의 `REVIEW.md`를 읽는다.
  - 원하면 발견이 있을 때 CI를 막는다. 위험이 낮은 PR을 자동 승인할 수도 있는데, 먼저 판정만 해 보는 Observe mode가 있다.
  - 발견을 틀렸다고 닫는 것과, 알지만 넘어가는 것을 나눈다.

다섯 가운데 목표 흐름의 6에 가장 가깝다. 그러나 대조하는 것은 PR과 이슈 맥락이고, 증거를 기준 항목마다 확인하는 것은 아니다 (추론).

### F. 공유 설정, skill, memory

- 지침은 workspace, 팀, 개인 층이 있고 기록이 남는다. skill은 개인 것을 팀에 나눈다([agents](https://linear.app/docs/agents-in-linear), [Linear Agent](https://linear.app/docs/linear-agent)). repo의 `AGENTS.md`도 읽는다.
- 자동화는 도구마다 승인 여부를 고르고, 켜기 전에 시험으로 돌려 볼 수 있다([문서](https://linear.app/docs/automations), [changelog](https://linear.app/changelog)).
- 사용자가 다루는 memory 기능은 읽은 문서에서 찾지 못했다.

### G. 뺀 것과 되돌린 것

[agent SDK를 만든 글](https://linear.app/now/our-approach-to-building-the-agent-interaction-sdk)이 버린 안과 이유를 적는다.

- 처음에는 agent를 담당자로 두었다. 책임이 누구에게 있는지 흐려져서 위임으로 바꿨다.
- agent의 일을 하위 이슈로 나타내는 안을 검토하고 버렸다.
- 사람의 inbox 알림을 agent에게 그대로 보내던 방식을 agent session으로 바꿨다.

---

## Grok Build

데스크톱의 Agents Window와 Terminal UI, 두 화면이 있다. 아래의 Projects는 Agents Window의 기능이다.

### A. 사람이 말하는 상대와 agent의 층

- Project를 열면 coordinator와 대화한다. 문서의 말은 「The coordinator doesn't write code itself」다([Projects](https://docs.grok.com/build/agents-window/agent/projects)). 계획하고, 맡기고, 끝난 일을 사람에게 가져온다.
- 직접 하지 않고 맡기기 때문에 사람의 말에 바로 답할 수 있다는 것이 문서가 드는 장점이다. 사람은 어느 agent든 열어 말할 수 있다.
- coordinator를 도구나 권한으로 막는지는 문서에 없다. 다른 기능에서 확인되는 강제 수준은 이렇다.

| 기능 | 막는 것 | 막지 않는 것 |
| --- | --- | --- |
| Plan mode | 승인 전 Markdown 밖의 편집 | shell을 통한 쓰기([문서](https://docs.grok.com/build/features/plan-mode)) |
| Ask mode | 편집, 삭제, shell. subagent에도 적용되고 자동 승인으로도 풀리지 않는다 | MCP 도구([문서](https://docs.grok.com/build/modes-and-commands)) |
| `readonly` subagent | 편집과 상태를 바꾸는 shell([문서](https://docs.grok.com/build/agents-window/subagents)) | 문서에 없다 |

- [공식 가이드](https://docs.grok.com/build/agents-window/help/ai-features/projects)가 싣는 운영 규칙은 **중간 관리자를 두지 말라**고 한다. 느려지고 맥락을 잃는다는 이유다. PR마다 worker 하나를 둔다. 목표 흐름은 앱 전체 agent → main agent → sub agent의 세 층이라 이 조언과 부딪친다.
- agent 사이의 메시지에는 상한이 있고, agent가 보낸 메시지는 사용자의 승인으로 치지 않는다([문서](https://docs.grok.com/build/features/agent-messaging)).

### B. 일의 시작과 격리

- Project는 repo 하나를 고르고 cloud에서 돈다. 다른 repo가 필요하면 coordinator가 접근을 청하고 그쪽에 agent를 띄운다([Projects](https://docs.grok.com/build/agents-window/agent/projects)).
- cloud agent는 repo 여럿인 환경을 쓸 수 있고, 바뀐 repo마다 PR을 연다([문서](https://docs.grok.com/build/agents-window/cloud-agent)).
- local에서는 이 Mac, 새 worktree, cloud 가운데 고른다.
- **worktree 정리를 조심할 사례다.** Agents Window는 개수 상한을 넘으면 오래된 worktree를 지우는데, git 상태를 보지 않아 commit하지 않은 일이 사라질 수 있다고 문서가 경고한다([문서](https://docs.grok.com/build/agents-window/configuration/worktrees)). Terminal UI의 정리는 저장하지 않은 일이 있으면 남긴다([문서](https://docs.grok.com/build/features/worktrees)).

### C. 진행과 「사람이 필요함」

- Terminal UI의 dashboard는 Needs input, Working, Idle, Inactive, Completed, Failed로 묶는다. 목록에서 들여다보고, 권한 요청에 그 자리에서 답한다([문서](https://docs.grok.com/build/features/dashboard)).
- Project에는 목록과 board로 보는 task가 있다. 새 Project는 늘 task 목록으로 시작하고, 상태마다 언제 쓰는지 적은 설명을 보고 coordinator가 분류한다([changelog](https://grok.com/product/build/changelog)).

### D. 설계가 구현자에게 가는 길

- Plan mode가 먼저 묻고, 고칠 수 있는 Markdown plan을 쓴다. Terminal UI에서는 줄마다 comment를 달고 승인한다. 자동 승인을 켜도 plan 검토는 건너뛰지 않는다([문서](https://docs.grok.com/build/features/plan-mode)).
- 공식 가이드는 일을 맡길 때 목표, 제약, 끝났다고 볼 기준을 적으라고 한다. 데이터로 가진 칸은 아니다.

### E. 끝났을 때

- **`/goal`** 은 확인할 수 있는 끝 상태를 받아 계속 일한다. 끝내기 전에 목표에 대어 스스로 점검한다([문서](https://docs.grok.com/build/modes-and-commands)). 일한 agent가 자기를 검사하는 구조다.
- cloud agent는 화면 캡처, 영상, log를 PR에 붙인다([문서](https://docs.grok.com/build/agents-window/cloud-agent/capabilities)).
- commit 뒤나 명령으로 도는 Agent Review가 있고([문서](https://docs.grok.com/build/agents-window/agent/agent-review)), PR에는 [Bugbot](https://docs.grok.com/build/agents-window/bugbot)이 있다. 위험도와 정책 파일로 승인을 정하는 agent도 있다([문서](https://docs.grok.com/build/agents-window/approval-agents)).
- [공식 가이드](https://docs.grok.com/build/agents-window/help/ai-features/projects)의 증거 규칙이 구체적이다.
  - 준비됐다는 판단은 worker의 보고를 옮기지 않고 coordinator가 직접 확인한다.
  - 녹화는 코드를 쓴 agent가 아니라 새 agent가 한다. 기대한 것이 아니라 있는 것을 찍게 하려는 것이다.
  - merge 상태와 CI 상태를 따로 말한다.
  - merge와 배포는 사람이 한다.

### F. 공유 설정, skill, memory

- **Project store**를 그 Project의 모든 agent가 함께 읽고 쓴다. 개인 store는 따로 있고, 개인 선호를 Project로 옮길 때는 승인한 것만 옮긴다([Projects](https://docs.grok.com/build/agents-window/agent/projects)).
- 가이드는 선호, 진행 기록, 반복 절차, 원칙을 파일로 나누고, 사람이 고쳐 준 것은 그 턴에 규칙으로 남기라고 한다.
- rule 파일, skill, plugin은 repo와 사용자 단위에 둔다([rule](https://docs.grok.com/build/features/project-rules), [skill](https://docs.grok.com/build/features/skills-plugins-marketplaces)).

home repo와 가장 가까운 것이 Project store다. 다만 agent들이 바로 쓰는 공유 폴더이고, 문서에서 git 저장소로 설명하지는 않는다.

### G. 뺀 것과 되돌린 것

- workflow script의 언어를 Rhai에서 JavaScript로 바꿨다([문서](https://docs.grok.com/build/features/workflows)).
- 기능을 되돌린 이유를 설명한 1차 글은 찾지 못했다. 중간 관리자를 두지 말라는 조언이 가장 가깝다.

---

## Pickle

Pickle, Inc.의 개인 비서 앱이다. 코딩 도구가 아니라서 B와 D는 해당이 없다. memory, 승인, 일의 보고만 본다.

### A. 사람이 말하는 상대

- 사람마다 agent 하나다. 채팅과 음성으로 말한다. 다른 사람을 상대할 때는 같은 기억을 가진 **clone**이 나선다.
- **clone의 제한은 서버가 강제한다고 밝힌다.** 읽기와 대화만 할 수 있고 예약, 결제, 파일 변경은 못 한다. 이 코드는 아직 공개되지 않아 설명을 믿어야 한다고도 적는다([글](https://pickle.com/how-your-pickle-protects-your-privacy)). 도구를 빼서 역할을 가둔 사례다.

### C · E. 승인과 보고

- 결제와 예약은 무엇을 얼마에 하는지 먼저 보이고, 동의한 범위에서만 한다. 직전에 금액이 늘면 다시 묻는다([도움말](https://pickle.com/help)).
- 전화는 실시간으로 볼 수 있고 끝나면 요약이 온다([App Store](https://apps.apple.com/kr/app/id6795790129)).
- 비밀번호와 카드 번호는 model을 거치지 않고 전용 도구가 넣는다. 자격 증명을 쓰기 전에 기록부터 남기고, 기록이 확인되지 않으면 쓰지 않는다([글](https://pickle.com/how-your-pickle-protects-your-privacy)).
- 읽어도 된다는 허락이 남에게 보내도 된다는 허락은 아니라고 구분한다. 그 판단은 model이 틀릴 수 있다고 인정하고, 보내기 전에 따로 검사하는 장치를 앞으로 넣고 싶다고 한다(같은 글).

### F. memory

- 대화에서 일기, 사용자에 대한 메모, 배운 주제를 쓴다. 사람이 앱에서 읽고 고치고 지운다([처리방침](https://pickle.com/ko/privacy-policy)).
- 많이 안다고 더 많이 말해도 되는 것은 아니라는 원칙을 둔다. 공유 설정은 상한이고, agent가 그 설정을 바꿀 수 없다. 연결한 서비스의 자동 공유는 기본이 꺼짐이다([글](https://pickle.com/how-your-pickle-protects-your-privacy)).

### 전화 사건

**아래 두 항목은 언론 보도다. 회사가 직접 쓴 글은 찾지 못했다.**

- 아침 브리핑을 달라는 말과 연말 호텔 정보를 묻는 말을 잘못 알아듣고 식당과 호텔에 전화를 걸었다. CEO가 SNS에서 전화 전 확인과 AI임을 밝히는 것을 의무로 하겠다고 했다([위픽레터, 2026-11-13](https://letter.wepick.kr/post/26702)).
- 통화 중에 사용자의 지난 대화 내용을 상대에게 말한 일도 있었다. 회사는 바로 고쳤다고 했다([디지털데일리, 2026-11-13](https://www.ddaily.co.kr/page/view/2026111317541426635)).

1차 원본으로 확인되는 것은 절반이다. 처리방침은 통화를 시작할 때 AI 비서임을 밝히도록 설계했다고 적는다([처리방침](https://pickle.com/ko/privacy-policy)). 전화 전 확인이 의무가 됐다는 말은 읽은 글에서 찾지 못했다. 보도에는 약속이 나오고, 사과라는 표현은 확인하지 못했다.

### G. 뺀 것과 되돌린 것

위의 보도 밖에는 찾지 못했다.

---

## 목표 흐름 가운데 이미 있는 것과 없는 것

**Paseo에 이미 있다.** worktree를 가진 workspace, agent가 workspace와 agent를 만드는 도구, 부모와 자식 관계, 재시작에도 남는 완료 알림, 권한 요청을 부모가 받는 길, UI와 CLI에서 같은 조작, diff comment와 PR merge, 사용자 정의 profile, 예약 실행.

**다섯 어디에도 없다.**

- repo 여럿이 함께 쓰는 설정과 지식을 사용자의 git 저장소 하나로 두는 home repo. 가장 가까운 것은 Grok Build의 Project store다.
- 모든 프로젝트의 local repo와 작업공간을 맡으면서 파일은 쓸 수 없는 앱 전체 agent 하나. Grok Build와 Copilot의 조율자는 Project마다 있다. Linear Agent가 가장 가깝다. 제품 전체에 걸쳐 있고, 낮은 수준의 도구가 없고, 구현은 coding session에 맡긴다. 그러나 다루는 것이 이슈이지 이 Mac의 worktree가 아니다.
- acceptance criteria를 데이터로 두고, 끝났을 때 항목마다 증거를 자동으로 대조하는 검사.
- local에서 repo 여럿의 worktree를 같은 branch로 묶는 작업공간. 앞선 조사의 Orca에는 있다.

---

## 아틀리에에 주는 선택지

결정이 아니라 고를 수 있는 것의 목록이다.

### 1. agent의 층

| 선택지 | 얻는 것 | 치르는 것 |
| --- | --- | --- |
| **1a. 세 층.** 앱 전체 agent → main agent → sub agent | 목표 흐름 그대로다. 앱 전체 agent 하나만 가르치면 된다 | 사람의 뜻이 두 번 옮겨진다. Grok Build 가이드가 말리는 모양이다 |
| **1b. 앱 전체 agent는 환경만 맡는다.** 작업공간을 만들고 상태를 알려 주고, 설계는 사람이 main agent와 한다 | 옮겨 말하는 일이 준다. 앱 전체 agent가 막혀도 일이 멈추지 않는다 | 앱 전체 agent와 끝까지 설계하는 흐름은 약해진다 |
| **1c. 정해진 지휘자가 없다.** 아무 agent나 도구로 지휘한다(Paseo) | 개념이 적다. 지금 GLOSSARY와 맞는다 | 무엇을 어디에 말할지 사람이 정해야 한다 |

어느 쪽이든 사람이 아래 agent에게 직접 말할 수 있어야 한다. Paseo, Copilot, Grok Build가 모두 그렇다.

자식의 질문과 권한 요청을 누가 받을지도 정해야 한다. Copilot은 질문을 자식에 남긴다. Paseo는 부모가 권한 요청에 답할 수 있다.

### 2. 앱 전체 agent의 쓰기 금지

| 선택지 | 강제되나 | 치르는 것 |
| --- | --- | --- |
| **2a. 지시문으로만** | 아니다 | 거의 없다. 어겨도 모를 수 있다 |
| **2b. Runtime의 읽기 전용 mode** | Runtime마다 다르다. Plan mode처럼 shell로 새는 것도, Ask mode처럼 shell까지 막는 것도 있다 | Runtime마다 확인해야 한다. Ask mode는 subagent까지 읽기 전용으로 만들므로, 쓰는 agent는 아틀리에 도구로 띄워야 한다 (추론) |
| **2c. 도구를 주지 않는다.** 편집과 shell 없이 아틀리에 도구만 준다(Linear의 방식) | 도구가 정말 빠졌다면 그렇다 | 코드를 읽는 도구도 따로 줘야 한다. ACP로 붙인 Runtime마다 내장 도구를 끌 수 있는지 확인해야 한다 |
| **2d. OS sandbox로 감싼다** | 그렇다 | 구현이 무겁다. Runtime이 제 설정과 대화를 쓰는 폴더는 열어 줘야 한다 |

2c와 2d는 함께 쓸 수 있다. 앱 전체 agent가 쓰기 권한을 가진 agent를 띄울 수 있으니, 금지는 「직접 하지 않는다」는 뜻이지 「영향을 못 준다」는 뜻이 아니다 (추론).

### 3. 완료와 검증

| 선택지 | 얻는 것 | 치르는 것 |
| --- | --- | --- |
| **3a. 알림만.** 끝나면 마지막 말을 전한다(Paseo) | 단순하다 | 끝난 것과 된 것을 나누지 못한다 |
| **3b. 일한 agent가 스스로 점검한다**(`/goal`) | 싸고 바로 고친다 | 자기 일을 자기가 본다 |
| **3c. 새 agent가 검사한다.** spec과 diff, 증거만 받는다 | 만든 쪽의 기대에 덜 끌린다 | 시간과 token이 든다. 검사도 틀릴 수 있다 |
| **3d. 기준을 데이터로 둔다.** spec folder의 항목마다 증거(test, 화면, commit)를 붙이고 빈 항목을 보인다 | 자동 검사와 사람의 리뷰가 같은 목록을 본다 | 본보기가 없다. 기준을 쓰는 부담이 사람에게 온다 |

3c와 3d는 함께 쓸 수 있다. 검사가 merge를 막을지, 알려만 줄지도 고를 것이다. Linear는 막지 않는 Observe mode부터 시작하게 한다. 증거를 commit에 묶으면 나중에 코드가 바뀌었을 때 낡은 증거를 가려낼 수 있다 (추론).

자동으로 되돌려 보내 고치게 한다면 반복 상한이 필요하다. Paseo의 workflow engine은 상한을 넘었을 때 할 일을 반드시 적게 한다([`packages/workflows`](https://github.com/getpaseo/paseo/tree/b8b48e60638421b916a61b023f2435a413d8ca2b/packages/workflows)).

### 4. 리뷰 화면

- **4a. diff와 줄 comment.** comment를 agent에게 바로 보낸다(Paseo). 가장 작은 출발점이다.
- **4b. 읽는 순서를 준다.** 핵심 변경부터 장으로 묶는다(Linear Guide). 큰 변경에서 값을 하지만, 묶는 일을 model이 하므로 빠뜨린 파일이 없는지 보여야 한다.
- **4c. 기준별 화면.** 기준마다 증거와 판정을 나란히 둔다. 3d를 고를 때만 된다. 다섯 제품에 본보기가 없다.

repo가 여럿인 작업공간이면 PR도 여럿이다. 한 화면에 묶을지, 어느 순서로 merge할지는 다섯 제품이 답을 주지 않는다.

### 5. dashboard와 inbox

- **5a. sidebar만.** 작업공간 행에 상태를 단다(Paseo).
- **5b. 상태별 묶음.** needs you / PR이 열림 / working / 끝남(Copilot Overview). 목표 흐름의 4에 가장 가깝다. 앞선 조사에서 Grok Bot과 Orca가 dashboard를 접은 것은 사람에게 조율할 일을 더 주었기 때문이므로, 사람이 옮기는 board보다 저절로 채워지는 묶음이 안전하다 (추론).
- **5c. inbox.** 답할 것만 모아 단축키로 넘기고 미룬다(Linear).

함께 정할 것이 셋 있다.

- 자식을 기다리는 상태를 working과 나눌지. Paseo는 나눈다.
- 상태를 누가 정할지. Linear처럼 앱이 활동을 보고 정하면 agent가 잘못 보고할 일이 준다.
- 실패를 「사람이 필요함」에 넣을지. Copilot은 넣고, GLOSSARY의 needs you도 그렇다.

### 6. home repo와 memory

| 선택지 | 얻는 것 | 치르는 것 |
| --- | --- | --- |
| **6a. home repo에 다 둔다.** 지시문, skill, memory를 git에 | 기록이 남고 되돌릴 수 있다. 어느 Runtime이나 읽는다 | agent가 쓸 때마다 commit과 충돌을 다뤄야 한다 |
| **6b. 나눈다.** 정한 규칙은 home repo, agent가 배운 것은 앱의 저장소 | 규칙과 추측이 섞이지 않는다(Copilot이 권하는 구분) | 두 곳을 봐야 한다 |
| **6c. 제안과 승인.** agent는 고칠 것을 제안하고 사람이 받아들인다 | 잘못된 기억이 퍼지지 않는다 | 승인할 일이 늘어난다 |

- 기억마다 출처(코드 위치, 사람의 말, 날짜)를 달면 낡은 것을 가려낼 수 있다(Copilot).
- home repo의 설정이 바뀌면 script가 함께 바뀔 수 있다. Copilot은 repo 설정이 바뀔 때마다 다시 믿을지 묻는다.
- 앱 전체 agent가 home repo를 고칠 수 있는지는 쓰기 금지와 부딪친다. 전용 도구로만 고치게 하거나, home repo도 작업공간에서 고치게 하는 길이 있다.

### 7. 승인할 일의 범위

목록을 「결제와 삭제」로 좁히지 말고 바깥에 닿는 일로 잡는 편이 Pickle의 사례에 맞는다 (추론). 아틀리에에서는 push, PR과 comment, 이슈 쓰기, 외부 메시지가 여기에 든다. agent가 전한 말은 사람의 승인으로 치지 않는다는 Grok Build의 규칙도 함께 볼 만하다.

---

## 확인하지 못한 것

- **Paseo.** 실행하지 않았다. `packages/workflows`를 언제 어디에 쓰려는지, 여러 repo 요청에 대한 maintainer의 계획은 모른다.
- **Copilot app.** 조율하는 쪽이 파일을 쓸 수 있는지, My work가 지금 앱에 어떤 모양으로 있는지 확인하지 못했다.
- **Linear.** 로그인해야 보이는 화면은 보지 않았다. Autopilot은 「coming soon」이라 다루지 않았다.
- **Grok Build.** coordinator의 쓰기 금지를 무엇이 강제하는지 모른다. `x.ai/build/changelog`는 막혀서 읽지 못했다.
- **Pickle.** 전화 사건에 대한 회사의 글과 CEO가 올린 원문을 확인하지 못했다. 서버 쪽 제한은 회사의 설명뿐이다.
- **아틀리에 쪽.** ACP로 붙인 Runtime마다 편집과 shell 도구를 끌 수 있는지는 조사하지 않았다. 2c를 고르려면 먼저 확인해야 한다.
