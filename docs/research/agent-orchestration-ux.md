# agent 오케스트레이션 UI 사례: Grok Bot · Muse · Claude Duet · Orca

조사를 부른 티켓: #665 bot은 무엇인가 (지도 #663). 조사일: 2026-12-13.

이 문서는 사실과 선택지만 적는다. 「bot은 무엇인가」의 결정은 #665에서 owner와 내린다.

용어. 아틀리에 용어는 `GLOSSARY.md`(develop `e137cf02`)를 따른다. agent session은 「agent」라고 쓴다. 다른 제품의 개념은 그 제품이 쓰는 영어 이름 그대로 둔다(Bot, thread, channel, workspace, project …). 특히 Orca의 workspace와 Claude Code의 project는 아틀리에의 작업공간 · 프로젝트와 다른 것이라 번역하지 않는다.

## 네 이름이 가리키는 제품

| 부른 이름 | 고른 제품 | 다른 후보 | 확신 |
| --- | --- | --- | --- |
| 그록봇 | **Grok Bot**. grok.com의 데스크톱 · 모바일 앱(x.ai 주소는 grok.com으로 넘어간다). 「always-on agents」 팀을 대화로 부린다. 2026-08-11 beta 공개 | X에서 답글로 부르는 `@grok`. Grok Bot 문서는 X에서 쓰는 `@bot`을 따로 두고, `@grok`도 함께 태그된 글에는 `@bot`이 답하지 않는다고 적는다([tag-on-x](https://docs.grok.com/grok-bot/tag-on-x)). 그러니 둘은 다른 것이다 | 높음. 이름이 정확히 같고, #665 본문의 「grok bot처럼 대화만으로」와도 맞는다 |
| 뮤즈 | **Muse**. Meta의 personal AI agent 앱. 2026-09-08 공개 | Meta의 **Muse Code**. terminal coding agent로 2026-08 beta, 08-31 정식. 아래 Muse 절 끝에 짧게 적었다 | 중간~높음. Grok Bot · Duet과 같은 갈래(제 cloud computer를 가진 proactive agent 앱, 2026년 가을 출시)라서 앱 쪽을 골랐다. 코딩 orchestration만 뜻했다면 Muse Code일 수 있다 |
| 듀엣 | **Claude Duet**. Anthropic의 proactive agent 앱. 2026-10-21 research preview, 2026-12-10 정식 | Google의 옛 「Duet AI」(지금의 Gemini for Workspace), Decagon의 「Duet」(고객지원 agent 빌더), GitHub의 이름 같은 소규모 저장소들 | 높음. 검색에 나온 2026년의 「Duet」 agent 앱 가운데 Grok Bot · Muse와 같은 갈래인 것은 이것이고, Claude Code session을 띄우고 지휘하는 기능이 있다 |
| 오르카 | **Orca**. Stably AI의 오픈소스 「agent development environment」(`stablyai/orca`, MIT). Claude Code · Codex 등을 git worktree마다 띄우고, Bots와 orchestration을 얹었다 | Microsoft Research의 Orca(2023년 소형 언어 모델), GitHub의 이름 같은 fork · 소규모 저장소들 | 높음. coordinator agent가 worker agent를 저마다의 worktree에 띄우는 데스크톱 앱이다. 별 약 17.9만 개 |

네 제품의 범위 차이를 먼저 적는다. Grok Bot · Muse · Claude Duet은 메일 · 캘린더 · 문서 같은 일반 업무를 하는 agent 앱이다. 코딩은 다른 제품(Grok Build Cloud Agent, Claude Code)에 넘긴다. Orca만 코딩 agent를 직접 다룬다. 그래서 아틀리에와 가장 가까운 비교 대상으로 **Claude Code의 Projects**(coordinator conversation 하나가 병렬 thread를 띄운다)를 덧붙였다. 상태 표시를 견주려고 Claude Code의 **agent view**도 짧게 넣었다.

## 읽은 원본

| 대상 | 원본 | 판 · 날짜 |
| --- | --- | --- |
| Grok Bot 공지 | [Introducing Grok Bot](https://grok.com/news/introducing-grok-bot) (`x.ai/news/…`는 여기로 308 redirect) | 2026-08-11 글, 2026-12-13에 읽음 |
| Grok Bot 디자인 글 | [Designing Grok Bot for a world of persistent agents](https://grok.com/news/designing-grok-bot) | 2026-09-03 글 |
| Grok Bot 문서 | `https://docs.grok.com/grok-bot/<page>.md`: overview, how-grok-bot-works, bots, chat-and-collaboration, settings-and-notifications, initiative, approvals-security-and-privacy, tag-on-x, faq, files-and-results, teams-and-enterprises, use-cases (`docs.x.ai`는 여기로 301 redirect) | 2026-12-13에 받음. 앱 최신판 1.11.1(2026-12-11, [changelog](https://grok.com/product/bot/changelog)) |
| Muse 공지 | [Introducing Muse](https://about.fb.com/news/2026/09/introducing-muse-personal-ai-agent/) | 2026-09-08 글(페이지에 2026-11-10 날짜도 함께 적혀 있다) |
| Muse 디자인 · 안전 글 | [How We Designed Muse](https://muse.ai/blog/how-we-designed-muse), [How We Built Safety Into Muse](https://muse.ai/blog/security-and-safety-for-ai-agents-our-approach-with-muse), [muse.ai](https://muse.ai/) | 2026-09-08 글 |
| Muse Code | [Muse Code: New plans and features](https://dev.meta.ai/resources/blog/muse-code-new-plans-and-features) | 2026-08-31 글 |
| Claude Duet 공지 | [Introducing Claude Duet](https://claude.com/resources/articles/claude-duet) | 2026-10-21 글, 2026-12-10 덧붙임 |
| Claude Duet 정식 공지 | [Work has a new rhythm with Claude Duet](https://claude.com/resources/articles/claude-duet-waitlist-lifted) | 2026-12-10 글 |
| Claude Duet 제품 · 도움말 | [제품 페이지 FAQ](https://claude.com/product/claude-duet), [Get started with Claude Duet](https://support.claude.com/en/articles/17631495-get-started-with-claude-duet) | 2026-12-13에 읽음(도움말은 「Updated this week」) |
| Orca 저장소 | [`stablyai/orca`](https://github.com/stablyai/orca) README | 최신 release [`v1.4.309`](https://github.com/stablyai/orca/releases/tag/v1.4.309)(2026-12-13), 2026-12-13에 읽음 |
| Orca 문서 | `https://orca.dev/docs/raw/<page>`: bots, bots/security, bots/use-cases, cli/orchestration, activity, notifications, model/agents-sessions, model/worktrees, model/multi-repo-projects. 그리고 [changelog](https://orca.dev/changelog) | 2026-12-13에 받음 |
| Claude Code 문서(비교) | `https://code.claude.com/docs/en/<page>.md`: agents, claude-projects, agent-view, cross-session-messaging | 2026-12-13에 받음 |

실행한 것은 없다. 앱을 설치하지도, 공식 영상을 보지도 않았다. 화면에 대한 설명은 문서의 글과 문서 그림의 설명(alt text, caption)에 기댄다.

---

## 요약

1. **사람을 마주하는 agent 수는 세 갈래로 나뉜다.**
   - **agent 하나만.** Claude Duet과 Muse는 사람마다 agent 하나다. 대화는 「one ongoing thread」(Duet), 「one long conversation in a main chat」(Muse)이다. 주제를 나누고 싶을 때 쓰는 channel(Duet) · side chat(Muse)이 따로 있다. 그래도 같은 agent이고, 기억을 같이 쓴다.
   - **orchestrator 하나에 일마다 worker.** Orca의 bot과 Claude Code Projects의 coordinator는 대화 하나에서 일을 받는다. 일은 worker(Orca) · thread(Projects)에 나눠 준다. 사람은 worker 쪽으로 들어가 직접 말할 수도 있다.
   - **역할마다 오래 사는 agent 여럿.** Grok Bot은 「한 job에 Bot 하나」인 roster다. 그중 하나인 primary Bot이 연락 창구로서 나머지를 조율한다.
2. **「작업 하나 = agent 하나」에 가장 가까운 것은 Projects의 thread와 Orca의 worker다.** Projects의 thread는 「each a separate session with its own context window that does one piece of work」이고, 저마다 branch와 PR을 가진다. Orca의 worker는 「a Claude Code or Codex session in its own new workspace (a git worktree)」다. 둘 다 사람이 그 agent를 열어 직접 말할 수 있다. Grok Bot의 Bot은 task 단위가 아니라 **오래 가는 역할**(job) 단위다.
3. **orchestrator가 worker의 모든 단계를 보지는 않는다.** Projects의 coordinator는 「sees what threads report back, not every step they take」이고, 전체 기록 대신 최근 메시지 · 최근 thread · project memory로 일한다. Orca의 worker는 끝날 때 `worker_done`을 정확히 한 번 보낸다. 거기에 요약(한 일 · 찾은 것 · 남은 것)과 바뀐 파일을 싣는다.
4. **context는 「짧은 글 + 매번 붙는 바탕 context」로 넘긴다. 대화 기록을 통째로 넘기는 곳은 없다.**
   - 짧은 글: Claude Code의 cross-session messaging은 「a piece of text one Claude writes to another, never the sender's conversation history or files」다. Grok Bot의 Bot 사이 넘김도 비동기 메시지이고, group chat 안에서는 text만 간다. Orca는 Task spec, worker 첫머리에 넣는 preamble, inbox mail을 쓴다.
   - 바탕 context: Projects는 project instructions(16,000자까지)와 project memory(`MEMORY.md`)를 모든 새 thread에 붙인다. Orca bot은 「what it's for」와 memory를 남긴다. Grok Bot은 Bot마다 memory를 두고, 이름 · 시간대 같은 몇 가지 사실만 모든 Bot이 같이 쓴다.
5. **Grok Bot은 dashboard · 배정 보드 · 명시적 handoff control을 검토했다가 뺐다.** 「Each one gave the user more coordination work. Instead, coordinating Bots handle routine routing and bring the user in when a decision requires judgment.」 Orca의 kanban 「Agent Dashboard」도 실험으로 끝나, 새 사용자에게는 더 이상 주지 않는다.
6. **여러 agent의 상태는 「sidebar 목록 + 주의 표시」와 「상태별 묶음」으로 보인다.**
   - Grok Bot: sidebar가 **Needs attention**(질문 · 승인 · handoff), **Unread activity**, working/typing을 나눈다. avatar의 움직임으로 idle · thinking · working · waiting · blocked · done을 보이고, hover하면 지금 하는 일이 뜬다.
   - Projects: Overview pane이 **Ready for review / Waiting on you / Working / Landing / Idle / Resolved**로 묶는다. 「Waiting on you」에는 답이나 승인을 기다리는 thread와 실패한 thread가 함께 들어간다.
   - Orca: sidebar 글리프(spinner, 주황 물음표 = 「waiting on you」, 초록 = done, 빨강 = failed, 회색 = idle)를 쓴다. 그 밖에 bot Home의 **Needs you**, Agents feed, 실험 단계의 Activity inbox가 있다.
7. **「사람이 필요하다」의 표시는 대체로 질문과 승인이다.** Projects와 Orca는 실패도 넣는다. 「끝났다」는 따로 친다. Projects는 PR이 열린 thread를 「Ready for review」로 따로 둔다. Orca는 CI · 리뷰 · 배포를 기다리는 일을 「Waiting」과 그 이유로 따로 표시한다.
8. **승인을 어디서 받는지가 갈린다.**
   - Projects: 승인 프롬프트는 그 thread 안에 있다. coordinator에게 「진행해」라고 말해도 thread는 계속 기다린다.
   - Orca: worker의 permission prompt가 coordinator에게 escalation으로 간다. 기본은 사람만 허락할 수 있다. 설정을 켜면 coordinator도 허락할 수 있고, 그때는 사람과 coordinator 중 먼저 답한 쪽이 이긴다.
   - Muse: 별도 Sentinel agent가 허락 · 거절 · 사람에게 묻기를 정한다. 승인 dialog는 「not via their conversation with Muse」, 곧 대화 밖의 UI에 뜬다.
   - Grok Bot · Duet: 대화 안에 승인 카드를 띄운다. 「Allow once / Always allow」를 고르고, 「이런 일은 먼저 물어라」 같은 규칙을 평이한 말로 저장한다.
9. **위험 조작의 기본값이 반대쪽 끝에 있다.** Orca는 모든 agent를 full-autonomy 플래그로 띄운다(Claude는 `--dangerously-skip-permissions`). 「the worktree itself is the sandbox」라는 이유다. bot의 기본 chat permission도 Full access다. Grok Bot · Duet · Muse는 Auto Review · auto mode classifier · Sentinel이 행동마다 검사한다. 보내기 · 결제 · 삭제는 묻고, 읽기 · 초안은 묻지 않는다.
10. **orchestrator의 자리.**
    - 첫 화면의 대화 하나: Duet의 main thread, Projects의 project conversation.
    - sidebar 맨 위에 고정: Grok Bot의 primary Bot은 별표가 붙고, 「Start new work with your primary Bot」이라고 한다.
    - 어디서나 `@`로 부르기: Orca는 어느 chat에서든 `@bot`을 부를 수 있다. Grok Bot은 X의 `@bot`, Slack, X Chat에서 부른다. Orca bot도 Slack · GitHub · Linear에서 부른다.
    - ⌘K palette: Grok Bot은 Bot과 group 사이를 이동하는 데 쓴다.
11. **작업이 시작되는 길은 「대화에서 orchestrator가 판단」, 「제안을 사람이 수락」, 「폼」, 「외부 이벤트」 네 가지다.**
    - 대화: Projects의 coordinator가 메시지마다 새 thread를 띄울지, 기존 thread에 넘길지, 그 자리에서 답할지 고른다.
    - 제안 수락: Projects의 Suggested threads, Duet의 suggested task, Grok Bot의 Suggested routine 카드.
    - 폼: Orca의 Create Workspace dialog.
    - 외부 이벤트: Orca bot은 Slack · Linear · GitHub과 schedule로, Grok Bot은 routine trigger로 시작한다.
    - 네 제품 가운데 worktree를 실제로 만드는 것은 Orca뿐이다(비교 대상인 Claude Code agent view도 배경 session마다 worktree를 만든다). Orca의 Multi-Repo Project는 workspace마다 「Task Folder」를 만든다. 그 안에서 모든 Git member가 같은 branch의 worktree를 가진다. 아틀리에의 작업공간(그룹 scope 위의 branch 하나, worktree 여러 개)과 모양이 가깝다.
12. **「대화로 다 한다」를 가장 멀리 민 것은 Grok Bot이다.** 개인 Bot에는 설명 칸도 「Bot settings」 페이지도 더는 없다. 하는 일을 바꾸려면 chat으로 말한다. 다만 Muse는 「deterministic UI is non-negotiable」이라며 승인 카드와 credential 저장소는 대화 밖에 남긴다. Grok Bot도 승인 카드 · Vault · Secure Form은 구조화된 UI로 둔다.

---

## 비교표

| 질문 | Grok Bot | Muse | Claude Duet | Orca | (비교) Claude Code Projects |
| --- | --- | --- | --- | --- | --- |
| 사람이 마주하는 것 | Bot roster. primary Bot이 창구이자 조율자, 나머지는 job마다 하나 | 내 Muse 하나. main chat + side chat | Claude 하나. main thread + channel(기억 공유) | bot 하나의 chat. 코드 일은 worker가 한다. 사람이 worker로 들어갈 수 있다 | project conversation(coordinator) 하나. thread를 열어 직접 말할 수 있다 |
| worker의 단위와 수명 | Bot = 오래 사는 역할. 코딩은 Grok Build Cloud Agent run | 안 보인다. 안에서 subagent를 띄운다(안전 글) | Claude Code session · project에 일을 넘긴다 | worker = worktree 하나의 agent session. 끝나면 자동으로 닫히거나 release된다 | thread = cloud session 하나, branch · PR 하나. 한 주 동안 움직임이 없으면 Resolved |
| 같은 agent가 설계부터 구현까지 | Bot은 memory를 유지하며 그 job을 계속 맡는다 | 하나뿐이니 같다 | 문서에 없다 | 문서로는 알 수 없다(재현 worker와 수정 worker가 같은지 적혀 있지 않다) | follow-up을 「thread already working in that area」로 보낼 수 있다 |
| 여러 agent 상태 | sidebar 주의 표시, avatar 움직임, hover. 계정당 약 50 Bot | avatar 아래 진행 중인 일 한 줄, 활동 기록, Goals tab | Tasks tab(active · saved · history, 입력이 필요하면 강조), main thread에 완료 · 결정 요청 글 | sidebar 글리프, bot Home의 Needs you, Agents feed, Activity inbox(실험) | Overview pane의 상태별 묶음, side panel 버튼의 점 |
| 사람을 부르는 표시 | Needs attention(질문 · 승인 · handoff), Bot별 알림(끝남 · 기다림) | 「meaningfully new or needs your input」일 때만 알림 | 끝났거나 검토가 필요할 때 알림, 몇 시간마다 check-in | Needs you(결정 · 로그인 · 승인), Waiting(+이유), 알림 · Dock badge | Waiting on you(답 · 승인 · 실패), Ready for review |
| 작업 시작 | Bot에게 메시지, primary가 넘김, routine, X `@bot`, Slack, 음성 | main chat, Goals | main thread, Tasks에 추가 · 제안 수락, Claude Code session 시작 | Create Workspace 폼, bot chat, Slack · GitHub · Linear, schedule | 대화에서 coordinator가 routing, Suggested threads |
| worktree · branch | 없다. Bot들이 cloud computer 하나를 같이 쓴다 | 없다. 사람마다 VM 하나 | 없다(Claude Code 쪽이 맡는다) | task마다 worktree. Multi-Repo면 같은 branch의 Task Folder | thread마다 clone + 새 branch, 필요하면 PR |
| context 넘김 | Bot 사이 비동기 메시지, group chat, 공유 파일. memory는 Bot마다 | 한 agent라 넘김이 없다. memory 파일을 직접 읽고 고칠 수 있다 | Claude 계정의 memory · skill · connector를 이어받는다. 지난 chat 검색. channel끼리 기억 공유 | Task spec + preamble, `worker_done` 요약, `ask`, decision gate, inbox mail | project instructions + memory, repo `CLAUDE.md`, thread의 보고 |
| 위험 조작 확인 | Auto Review, 승인 카드(Allow once · Always allow · Deny), Ask first 규칙, 초안 검토 | Sentinel이 판정, 대화 밖 dialog, grant 범위(one-time ~ perpetual) | auto mode classifier, 추천이 붙은 카드, 결제는 늘 묻는다, 금지 행동 | 기본 full autonomy. bot은 Ask for approval로 바꿀 수 있다. worker prompt는 coordinator에게 escalation | thread 안에서 승인, auto mode |
| orchestrator의 자리 | sidebar 별표 primary Bot, ⌘K, X · Slack · 모바일 · 음성 | 앱의 main chat, WhatsApp | 별도 앱의 main thread(iOS · Android · Mac · web) | sidebar Bots 칸, 어느 chat에서든 `@bot`, Slack · GitHub · Linear | sidebar의 Projects, 대화 + Overview pane |

---

## Grok Bot

만든 곳: grok.com(공지문은 회사를 SpaceXSI로 적는다). 데스크톱(macOS · Windows · Linux)과 iOS · Android에서 돈다. Bot은 cloud에 있는 공유 computer에서 일한다.

### 1. 누구를 마주하나

- 주요 대상은 대화가 아니라 Bot이다. 「the main objects in Grok Bot are Bots, not conversations. A Bot has a name. It has an avatar and a title. It remembers its conversations with you.」([디자인 글](https://grok.com/news/designing-grok-bot) 「From chat history to a Bot roster」)
- **primary Bot**은 「your main point of contact. It checks in with you on its own and coordinates work with your other Bots」다. 나머지 Bot은 「Most Bots work best with one clear job」이다. 같은 종류의 요청이 제 출처 · 규칙 · 일정을 갖고 되풀이되면 Bot을 따로 만들라고 한다. 직접 만들어도 되고 primary Bot에게 만들게 해도 된다([how-grok-bot-works](https://docs.grok.com/grok-bot/how-grok-bot-works) 「Your primary Bot and Bots with one job」, [bots](https://docs.grok.com/grok-bot/bots) 「Your primary Bot」).
- 공지문에 따르면 사내에서는 「one to manage the others」 구조를 쓴다. 「A chief of staff sits on top, with a specialist for each lane」([공지](https://grok.com/news/introducing-grok-bot) 「Work with many Bots at once」). 디자인 글은 이것이 사용자들 사이에서 저절로 생긴 패턴이라고 적는다(「Organizing intelligence」).
- Bot은 task 단위가 아니라 **오래 가는 역할**이다. 대화 주제가 다른 오래 가는 job으로 바뀌면 「Start a thread or a new Bot」하라고 한다([chat-and-collaboration](https://docs.grok.com/grok-bot/chat-and-collaboration) 「Keep conversations effective」). Bot 수는 계정당 약 50개, group chat 하나에 6개로 제한된다(디자인 글 「The disappearing interface」).

### 2. 여러 agent의 상태

- **sidebar roster.** Bot을 pin하거나, section으로 묶거나, 숨길 수 있다. 숨긴 Bot도 routine은 계속 돈다([bots](https://docs.grok.com/grok-bot/bots) 「Organize your roster」).
- **주의 표시.** 「The sidebar distinguishes: **Needs attention** for a question, approval, or handoff · **Unread activity** for a new result · Working or typing status」([settings-and-notifications](https://docs.grok.com/grok-bot/settings-and-notifications) 「Understand attention states」).
- **avatar가 상태를 나른다.** 상태마다 표시를 따로 두지 않았다. avatar의 움직임으로 Idle · Thinking · Working · Waiting · Blocked · Done을 보인다. 실행 상세는 처음에 다 보여 주지 않는다. 움직임으로 「일하는 중」만 알리고, hover하면 지금 하는 행동이 뜬다. 사용자 조사에서 상세를 원한 이유가 주로 「잘 가고 있다」는 안심이었다고 적는다(디자인 글 「Presence as interface」).
- **Bot의 computer는 세 단계로 보인다.** Status(title bar 아이콘이 보라색), Preview(고정 side panel), Takeover(전체 화면으로 열어 조작한 뒤 돌려줌). 「The more prominent we made the computer, the more the product encouraged users to supervise it.」(디자인 글 「Their computer, not yours」)
- **알림.** Bot마다 켜는 알림은 「when that Bot finishes or is waiting for you」에 온다. 데스크톱을 쓰는 중이면 데스크톱으로만 온다. Bot이 입력을 기다리면 약 3분 뒤 휴대폰에도 알린다([settings-and-notifications](https://docs.grok.com/grok-bot/settings-and-notifications) 「Control notifications」).
- **뺀 것.** 「We considered adding dashboards, assignment boards, and explicit handoff controls to manage these groups. Each one gave the user more coordination work.」(디자인 글 「Organizing intelligence」)

### 3. 작업이 시작되는 길

- Bot에게 메시지를 보낸다. 글, 첨부, 받아쓰기, 음성 통화, `@` mention, 진행 중에 덧붙이는 지시 모두 된다([chat-and-collaboration](https://docs.grok.com/grok-bot/chat-and-collaboration) 「Message a Bot」).
- Bot 만들기는 sidebar의 **+** 나 `Cmd/Ctrl+N`이다. 만들면 새 Bot과의 chat이 열리고, 첫 메시지로 job · 출처 · 승인 경계를 준다. 기존 Bot이 집중된 Bot을 제안하거나 직접 만들 수도 있다([bots](https://docs.grok.com/grok-bot/bots) 「Create a Bot」). 「dr eggbot」 template은 몇 가지를 물은 뒤 job마다 Bot을 하나씩 세워 준다([how-grok-bot-works](https://docs.grok.com/grok-bot/how-grok-bot-works) 「Best practices」).
- routine은 schedule이나 event(PR 열림, Slack 메시지, webhook …)로 Bot을 깨운다. 「A prompt can start a session, but so can a schedule, an event, or another Bot.」(디자인 글 「Work that keeps moving」)
- X에서 `@bot`을 태그하면 그 글이 「main Bot」의 task가 된다. X에는 확인 답글만 달리고, 일과 결과는 앱의 그 Bot 대화에 남는다([tag-on-x](https://docs.grok.com/grok-bot/tag-on-x)).
- **worktree · branch는 없다.** Bot들은 cloud computer 하나를 같이 쓴다. 「Each Bot gets its own screen, so several Bots can work at once」이지만, 파일과 browser 로그인은 Bot 사이에 격리되지 않는다([how-grok-bot-works](https://docs.grok.com/grok-bot/how-grok-bot-works) 「3. It signs in and buys the pass」, 「Security」). 코딩은 Bot이 Grok Build의 Cloud Agent에 넘긴다. 그 run은 「on separate computers」에서 돈다. 대화에는 Cloud Agent 카드가 뜨고, 결과 파일과 **View PR**이 붙는다([files-and-results](https://docs.grok.com/grok-bot/files-and-results) 「Results from Cloud Agents」, [teams-and-enterprises](https://docs.grok.com/grok-bot/teams-and-enterprises) 「Cloud Agents」).

### 4. context 넘김

- **Bot에서 Bot으로.** 「A Bot can send an asynchronous message to another Bot. The receiving Bot wakes, handles the request, and can reply later. You can see the handoff in the conversation.」 단계마다 주인을 하나만 두라고 권한다(「Parallel handoffs create duplicate work and noisy updates」). Bot끼리 메시지를 막는 스위치는 없다. 말로 지시해야 한다([chat-and-collaboration](https://docs.grok.com/grok-bot/chat-and-collaboration) 「Let Bots hand work off」, 「Stop Bots from messaging each other」).
- **group chat.** 2~6개 Bot을 넣고 공유된 결과와 보이는 handoff를 위해 쓴다. 「Bot-to-group handoff messages are text-only」다. 각 Bot은 제 memory를 유지하고, group에서는 서로의 memory를 보지 못한다(「Start a group chat」, [bots](https://docs.grok.com/grok-bot/bots) 「Across chats, Bots, and calls」).
- **경계.** 디자인 글은 이렇게 적는다. 「Tools and Skills live at the account level … Memory and Routines belong to the Bot … capabilities can be shared broadly while context remains with the role that needs it.」(「Organizing intelligence」) 이름과 시간대 같은 몇 가지 사실만 모든 Bot이 같이 쓴다([how-grok-bot-works](https://docs.grok.com/grok-bot/how-grok-bot-works) 「1. It checks its memory」).
- Cloud Agent에 넘길 때 Bot의 memory가 같이 가는지는 문서에 없다.

### 5. 확인 · 승인

- **Auto Review**가 명령 실행 · app 사용 · computer 조작을 하나하나 검사한다. 대부분은 그냥 지나가고, 사람이 필요한 것만 대화에 승인 카드로 뜬다. 고르는 것은 **Allow once / Always allow**(규칙으로 저장) / **Deny**다. 사용자는 「send an email」처럼 평이한 말로 **Ask first / Allow automatically** 규칙을 더한다([approvals-security-and-privacy](https://docs.grok.com/grok-bot/approvals-security-and-privacy) 「Review an action」, 「Configure auto review」).
- 경계를 정해 두라고 권하는 행동: 메시지 · 초대 보내기, 게시, 구매 · 송금, 삭제 · 덮어쓰기, 권한 변경, production 변경, 법적 약관 수락(같은 문서 「Set a boundary in the request」).
- **카드의 수명.** chat에서 시작한 일의 카드는 만료되지 않는다. routine이나 배경 일이 띄운 카드는 30분 뒤 만료된다. 새 메시지를 보내면 열린 카드가 닫힌다(같은 문서 「If you don't answer」).
- 밖으로 나가는 email · Slack 메시지는 기본으로 **초안 카드**(「Needs approval」)가 된다. 사람이 **Send**를 눌러야 나간다(chat-and-collaboration 「Review a draft before it is sent」).
- 문서끼리 어긋나는 곳이 하나 있다. chat-and-collaboration은 「Approval requests … do not appear in a group」이라고 적는다. approvals 문서는 「In a group chat, only the person whose message the Bot is answering can approve」라고 적는다.

### 6. orchestrator의 자리

- primary Bot은 sidebar에서 별표로 구분된다. 「Start new work with your primary Bot.」([initiative](https://docs.grok.com/grok-bot/initiative), [how-grok-bot-works](https://docs.grok.com/grok-bot/how-grok-bot-works))
- primary Bot만 먼저 말을 건다. check-in 때 connected app · chat · memory · routine을 읽고, 맡을 만한 일을 「제안」한다. routine을 스스로 만들지는 않고 **Suggested routine** 카드로 내민다([initiative](https://docs.grok.com/grok-bot/initiative)).
- 부르는 곳: 데스크톱 · 모바일 앱, X Chat, X의 `@bot`, Slack(Team Bot), 음성 통화([faq](https://docs.grok.com/grok-bot/faq) 「Where do I talk to Grok Bot?」). macOS에서는 1.11.1부터 menu bar의 「Point and Chat」으로 화면의 무엇이든 가리키며 Bot에게 물을 수 있다([changelog](https://grok.com/product/bot/changelog) 2026-12-11).
- 앱 안의 이동은 `Cmd/Ctrl+K` palette(Bot · group 전환, 지난 메시지 · 파일 · routine 찾기)와 `Cmd/Ctrl+1~9`(sidebar Bot)로 한다([chat-and-collaboration](https://docs.grok.com/grok-bot/chat-and-collaboration) 「Find prior work」, 「Keyboard shortcuts」).
- **설정은 대화로 옮겼다.** 「Personal Bots no longer have a description or a **Bot settings** page; to change what a Bot does, tell it in chat.」([bots](https://docs.grok.com/grok-bot/bots) 「Edit a Bot」) 디자인 글의 마지막 절은 창 · panel control, computer-view 옵션, agent metadata를 뺀 이야기다. 기준은 「Did this help someone delegate, or did it give them one more thing to manage?」였다.

---

## Muse (Meta)

만든 곳: Meta. iOS · Android · web(muse.ai)에서 돌고, WhatsApp에서도 말을 건다. 사람마다 「Muse Secure VM」(Linux, browser 포함) 하나를 쓴다([muse.ai](https://muse.ai/), [공지](https://about.fb.com/news/2026/09/introducing-muse-personal-ai-agent/)).

### 1. 누구를 마주하나

- 사람마다 Muse 하나다. 이름 · avatar · 성격을 사용자가 정한다. 「making them truly yours was critical to the product」([How We Designed Muse](https://muse.ai/blog/how-we-designed-muse) 「Evolving From an Assistant to an Agent」).
- 대화는 「one long conversation in a main chat」이다. turn을 기다리지 않고 끼어들거나 여러 일을 한꺼번에 보낼 수 있다. 일이 복잡해져 주제별로 context를 나누고 싶어 하는 사람이 있어서 **side chat**을 만들었다(같은 절).
- 안에서는 여러 agent가 돈다. 안전 글은 「launches swarms of subagents」라고 적는다. VM이 「concurrent sub-agents and crons」를 감당하고, browser 일은 「special browser sub-agent」가 맡는다([안전 글](https://muse.ai/blog/security-and-safety-for-ai-agents-our-approach-with-muse) 첫머리, 「The Lay of the Land」, 「Browser」). 다만 사용자가 subagent를 보거나 그것과 말하는 UI는 읽은 원본에 없다.

### 2. 여러 일의 상태

- 「under the Avatar, you'll see a snippet of what it's working on. Tapping on your Muse avatar will show you its full activity log as well as permissions you've approved.」 memory 파일도 사용자가 직접 읽고 고친다(디자인 글 「Background work and transparency」).
- **Goals tab**: 「a clear view of everything Muse was tracking for us, and its plan to get there」. 거기서 직접 다루거나 chat으로 말한다(「Goals and tracking」). **Ideas** tab은 제안을 모은다(「Finding the magic」).
- 알림 기준은 이렇다. 배경 일을 마치면 결과가 알릴 만한지 평가하고, 「notifies you only when something is meaningfully new or needs your input」(「Muse Is an Agent That Can Actually Do Things」). 먼저 보내는 메시지의 문턱은 높게 두었다. 메시지가 순서 밖에서 오므로 chat bubble로 생각의 경계를 나눴다(「Evolving From an Assistant to an Agent」).

### 3. 작업이 시작되는 길

- main chat에 말하거나 goal을 준다. Muse가 계획을 세우고 「continues to work on a schedule and in response to relevant events」(디자인 글). worktree · branch 개념은 없다.

### 4. context 넘김

- 사람이 마주하는 agent가 하나라서 사람 쪽에서 보이는 넘김이 없다. memory는 대화 사이에 이어진다(디자인 글). subagent 사이의 넘김은 학습 데이터 설명에 「tool calls and subagent handoffs」라는 말로만 나온다(안전 글 「Our Policy Around Data」).

### 5. 확인 · 승인

- **Sentinel**은 Muse와 따로 도는 agent다. 「the sole permission authority for approval to perform actions with connectors … and for all egress over the network. Muse proposes actions, but only Sentinel can grant permission」. Sentinel은 사용자가 정한 connector policy로 허락 · 거절 · 묻기를 정한다(안전 글 「A Built-In Sentinel」).
- **승인은 대화 밖에서 받는다.** 「A dialog is presented to the user directly within the client UI — not via their conversation with Muse — and their answer is routed directly back to Sentinel」. 허락의 범위는 one-time · session · task · 시간 제한 · perpetual 가운데 Sentinel이 고른 것을 사용자가 고른다. 「Approvals … are strict capabilities, not conversational suggestions.」(같은 글 「Human in the Loop」)
- 디자인 쪽의 이유: 「we were deliberate about where deterministic UI is non-negotiable: structured approval cards with clear accept/reject actions, and secure storage for your credentials」. 「banner blindness」를 피하려고, 되돌리기 어려운 일에서만 멈추는 것을 기본으로 둔다(디자인 글 「Deterministic controls」).

### 6. orchestrator의 자리

- 앱의 main chat이 곧 자리다. WhatsApp에서도 같은 Muse에게 말한다([공지](https://about.fb.com/news/2026/09/introducing-muse-personal-ai-agent/)).

### 다른 후보: Muse Code

terminal coding agent다. 2026-08-31 정식판에서 세 가지가 들어왔다. ([Muse Code: New plans and features](https://dev.meta.ai/resources/blog/muse-code-new-plans-and-features))

- inter-session messaging: Unix socket으로 session끼리 메시지를 주고받는다.
- workflow: 큰 일을 subagent 팀으로 나눈다. `/workflows`에서 진행을 보고 멈추거나 다시 시작한다. 「Completed runs return one final result」.
- SDK.

UI는 CLI뿐이어서, 「오케스트레이션 UI」 비교에서는 부차적이다. 참고로 Orca의 orchestration CLI는 worker agent로 `--agent muse`를 받는다([Orca orchestration](https://orca.dev/docs/cli/orchestration)).

---

## Claude Duet (Anthropic)

만든 곳: Anthropic. 별도 앱이다(iOS · Android · Mac · web `claude.ai/duet`). 2026-12-10에 research preview를 벗어났다. cloud VM과 browser에서 일한다([GA 공지](https://claude.com/resources/articles/claude-duet-waitlist-lifted)).

### 1. 누구를 마주하나

- Claude 하나다. 「In Claude Duet, Claude messages you first, in one continuous thread it keeps organized.」 제품 FAQ는 「like a chief of staff would」라고 적는다([제품 페이지](https://claude.com/product/claude-duet) FAQ).
- 「Your main thread stays in one place … You can also start separate channels for different topics, and they share the same memory.」([도움말](https://support.claude.com/en/articles/17631495-get-started-with-claude-duet) 「How Claude Duet works」) 정식 공지는 「channels are where you talk about the work with Claude」라고 적는다.
- **다른 Claude agent를 지휘한다.** 「You can now start a project or Claude Code session from the app, and choose what it can read and act on. Claude Duet can message your Claude Code sessions and projects …」([GA 공지](https://claude.com/resources/articles/claude-duet-waitlist-lifted) 「One place to coordinate across other Claude products」). 도움말은 예를 든다. 「you can ask it to start a Claude Code session or to post an update in a project」. classic project에는 메시지를 보낼 수 없다(도움말 「Work with projects, Claude Code, and Cowork」).

### 2. 여러 일의 상태

- **Tasks tab**: 「a to-do list you share with Claude Duet. Your active tasks, tasks you've saved for later, and your history are in one place, and tasks that need your input are highlighted.」 task가 끝나거나 결정이 필요하면 main thread에 글을 올린다(도움말 「Keep track of tasks」). 끝난 결과물은 **Make** tab에 모인다(「How Claude Duet works」).
- 아침 brief를 보내고, 몇 시간마다 connected app을 확인한다. 「You'll receive a notification when the task is complete or needs your review.」([공지](https://claude.com/resources/articles/claude-duet) 「How Claude Duet works」)
- 정식판에서 check-in과 승인 요청을 줄였다. email · calendar · 문서 일을 시작하기 전에 묻는 횟수가 약 3분의 1 줄었다. 결정을 구할 때는 추천을 붙인다(GA 공지 「Finding the right balance with check-ins and approvals」).

### 3. 작업이 시작되는 길

- main thread에 글이나 음성으로 말한다. Tasks에 task를 더하거나 제안된 task를 수락하면 「Claude Duet starts on it right away」(도움말). worktree · branch는 Duet이 다루지 않는다. 코드는 Claude Code session(cloud 또는 Remote Control로 내 Mac)이 맡는다.

### 4. context 넘김

- 「Claude Duet carries over your memory, skills, and connected apps from your Claude account」. 지난 chat(Duet과 Claude 양쪽)도 검색한다(도움말 「How Claude Duet works」, 「Search your past chats」).
- Duet이 Claude Code session을 시작할 때 무엇을 넘기는지는 읽은 원본에 없다. 이미 있는 session에 보내는 것은 「message」다. Claude Code의 cross-session messaging 문서는 session 사이의 message를 「a piece of text one Claude writes to another, never the sender's conversation history or files」라고 정의한다([cross-session-messaging](https://code.claude.com/docs/en/cross-session-messaging)). 다만 Duet이 이 기능을 쓰는지는 확인하지 못했다.

### 5. 확인 · 승인

- 중요한 행동(email 보내기, 결제) 전에 묻는다. 「When Claude Duet needs a decision from you, it shows a card with its recommendation. Select "Allow once" …」 「이건 묻지 마」 같은 규칙은 말로 주거나 Settings > Rules에서 고친다. 결제는 routine이나 규칙이 있어도 늘 묻는다. 증권 거래 · 계좌 사이 송금 같은 일은 승인을 받아도 하지 않는다(도움말 「Choose when Claude Duet asks first」, 「Limitations」).
- 행동은 「auto mode classifier」가 승인한다. Claude Code를 지키는 것과 같은 장치다([공지](https://claude.com/resources/articles/claude-duet) 「Safety and discretion are built in」).
- Claude Code session에 메시지를 보낼 때의 확인은 두 원본이 다르게 적는다. 도움말: 「It's designed to ask before it messages a session, task, or project, unless you choose to always allow it」. GA 공지: 「Claude Duet can message your Claude Code sessions and projects without a permission card each time, and Auto mode checks each one」.

### 6. orchestrator의 자리

- Claude 앱과 따로 떨어진 앱이고, 그 첫 화면이 main thread다. 「Claude Duet lives in its own app, separate from the main Claude app」([공지](https://claude.com/resources/articles/claude-duet) 「Get started」). 정식 공지에는 사용자 말이 실려 있다. 「It's my primary surface throughout the day, where I see what I need to focus on and delegate everything else.」

---

## Orca (Stably AI)

만든 곳: Lovecast Inc. d/b/a Stably AI. 오픈소스(MIT)이고 데스크톱(macOS · Windows · Linux)과 모바일 companion이 있다. 사용자의 Claude Code · Codex 등 CLI agent를 제 subscription으로 돌린다([README](https://github.com/stablyai/orca), [llms.txt](https://orca.dev/llms.txt)).

### 1. 누구를 마주하나

두 층이 있다.

- **bot.** 「Each bot has a name, a purpose, a memory and automations, and lives in a folder on one computer.」 「For code changes, the bot hands the work to a worker: a Claude Code or Codex session in its own new workspace (a git worktree) … Workers show up under the bot in the sidebar, and their pull requests come back to the bot.」([bots](https://orca.dev/docs/bots) 「Give it a first job」)
- **orchestration(실험).** 「Hand a big task to one agent. It splits the work, starts worker agents in their own workspaces, and brings their results back to you.」([README](https://github.com/stablyai/orca) 「Orchestrate Agents」) CLI 문서는 이것을 「structured multi-agent layer: a **Run** (namespace + coordinator inbox), **Tasks**, **Dispatches**, supervised **workers**, messages, and decision gates」라고 정의한다. Settings → Experimental에서 켜야 하고, 실험용 Orchestration panel은 「temporarily unavailable」이다([orchestration](https://orca.dev/docs/cli/orchestration)).

사람은 worker로 직접 들어갈 수 있다. 「select the worker under the bot in the sidebar. You get its worktree with the editor, terminal and browser, where the worker left off.」([bots](https://orca.dev/docs/bots) 「Step in」)

같은 worker가 재현부터 수정까지 이어 가는지는 문서로 알 수 없다. use case 글은 이렇게만 적는다. 「It starts a worker in a new git worktree that reproduces the bug … It asks before it writes a fix. Once you agree, a worker fixes it」([use-cases](https://orca.dev/docs/bots/use-cases) 「Fix a bug someone reports in Slack」).

worker는 helper worker를 「Nested worker depth」(기본 4)까지 띄울 수 있다([orchestration](https://orca.dev/docs/cli/orchestration)).

### 2. 여러 agent의 상태

- **글리프.** agent tab과 worktree 행이 같은 표시를 쓴다. Spinner = working, 주황 물음표 = 「waiting on you (permission / needs input)」(sidebar의 「Needs You」 수도 같은 글리프), 초록 = done, 빨강 = 「blocked, interrupted, or failed」, 회색 = idle. 상태는 terminal의 OSC title과 agent hook에서 읽는다([agents-sessions](https://orca.dev/docs/model/agents-sessions) 「State indicators」).
- **bot Home.** 「what needs you first, then what it's working on, then its automations」. 결정 · 로그인 · 승인 요청은 **Needs you**에 쌓이고, 제안된 답 가운데 고르거나 직접 답한다. CI · 리뷰 · 배포를 기다리는 일은 **Waiting**과 그 이유로 보인다([bots](https://orca.dev/docs/bots) 「Talk to it」).
- **Agents feed.** 모든 worktree의 완료, 막힌 질문, 미읽음, worktree 생성을 한 곳에 모은 시간순 feed다. 실험 단계의 **Activity inbox**는 끝난 turn, 기다리는 agent, bot의 Needs you, 접근 요청을 한 목록에 모은다. 단 「Running work and dispatched child workers do not appear in this inbox」([activity](https://orca.dev/docs/activity)).
- **알림.** working에서 idle로 바뀌면 system 알림 · 소리 · worktree chip이 뜬다. header bell과 Dock badge도 있고, workspace마다 끌 수 있다([notifications](https://orca.dev/docs/notifications)).
- **kanban은 접었다.** 「The Agent Dashboard is an experiment that is no longer offered to new users」. 칸은 Needs You / Working / Done / Idle이었다([agents-sessions](https://orca.dev/docs/model/agents-sessions) 「Agent dashboard」).

### 3. 작업이 시작되는 길

- **폼.** Create Workspace dialog에서 Project · Run on(이 컴퓨터, SSH, 원격 서버) · agent · start-from ref를 고르고, GitHub · Linear · Jira · GitLab 항목을 연결한다. 제출하면 dialog는 바로 닫히고 `git fetch`와 `git worktree add`는 배경에서 돈다. 진행은 sidebar 행에 보인다([worktrees](https://orca.dev/docs/model/worktrees) 「Creation runs in the background」, 「Create dialog」).
- **Multi-Repo Project.** 「When you create a new workspace in a Multi-Repo Project, Orca materializes a **Task Folder** containing an isolated Git worktree on the same branch for every Git member」. 그 안에서 agent는 모든 member 저장소를 함께 읽고 고친다. Source Control panel이 member PR을 모아 보인다([multi-repo-projects](https://orca.dev/docs/model/multi-repo-projects)).
- **bot · coordinator.** bot chat, Slack · GitHub · Linear mention, schedule · webhook으로 시작한다([bots](https://orca.dev/docs/bots)). coordinator는 `worker-start --worktree new-child`로 worker의 worktree를 제 workspace 아래에 만든다([orchestration](https://orca.dev/docs/cli/orchestration)).

### 4. context 넘김

- **Task와 preamble.** Task는 「a work item with a spec, dependencies, and status」다. 「Dispatched workers receive a preamble that tells them how to communicate with the coordinator」([orchestration](https://orca.dev/docs/cli/orchestration) 「Core model」, 「Worker contract」).
- **보고.** worker는 `worker_done`을 「exactly once, even on failure」 보낸다. 거기에 「a short `--body` summary: what was done, what was found, and what remains」, 결과(`succeeded|failed`), 바뀐 파일을 싣는다.
- **질문.** worker는 local TUI prompt 대신 `orca orchestration ask`로 coordinator에게 묻고 turn을 끝낸다. 답은 mail로 와서 worker를 깨운다. coordinator가 Task DAG를 막고 결정을 기록하는 **decision gate**도 있다.
- **메시지.** inbox mail이다. 「Orca never types your words into a terminal agent's input (it reads mail through `check`)」. 진행 메모는 500자까지인 `task-update --note`로 남긴다.
- **bot 쪽.** 첫 일을 마치면 「writes down what it's for, so every later chat starts from the same place」. 배운 것은 memory에 쌓고, 밤에 정리한다(「Memory upkeep」). 항목을 다른 bot에 재배정하면 「wakes it with the handoff」이고, 항목은 링크 · 댓글 · 상태를 유지한다([bots](https://orca.dev/docs/bots) 「Reassign an item」).

### 5. 확인 · 승인

- **기본은 full autonomy.** 「Orca launches every supported agent with its full-autonomy permission flag pre-applied … The intent is that the worktree itself is the sandbox」([agents-sessions](https://orca.dev/docs/model/agents-sessions) 「Launch defaults」). bot도 「Orca's default chat permission is Full access」다. 남이 부를 수 있는 bot이나 외부 글을 읽는 bot은 **Ask for approval**로 바꾸라고 권한다([bots/security](https://orca.dev/docs/bots/security) 「Permissions」).
- **worker의 permission prompt.** prompt는 coordinator에게 escalation으로 간다. 「Only a person can allow it」이 기본이다. 설정 「Let coordinators approve worker permission prompts」를 켜면 coordinator도 허락할 수 있다. 「The user still sees Allow and Deny, and the first answer wins.」 coordinator는 이유를 붙여 거절하고 다른 길로 가게 할 수도 있다([orchestration](https://orca.dev/docs/cli/orchestration)). 1.4.268부터는 사람이 coordinator chat에서 worker의 prompt에 답할 수 있다([changelog](https://orca.dev/changelog)).
- bot use case는 위험한 단계 앞에서 **Needs you** 질문으로 멈춘다(「Start a fix?」).

### 6. orchestrator의 자리

- sidebar에 **Bots** 칸이 있고, bot 아래에 그 worker가 달린다. 「In any Orca chat, type `@` to mention a bot and bring it into the conversation.」([bots](https://orca.dev/docs/bots) 「Talk to it」)
- 밖에서도 부른다. Slack(bot마다 Slack app 하나), GitHub mention, Linear `@Orca <bot>`. Slack thread에는 「Open this thread in Orca」 링크가 붙는다.
- worktree 사이 이동은 `Cmd-J` Jump Palette로 한다([llms.txt](https://orca.dev/docs/llms.txt) 「Quick Open & Jump Palette」).

---

## (비교) Claude Code Projects와 agent view

Anthropic의 Claude Code 문서는 여러 일을 한꺼번에 하는 방법을 다섯으로 나눈다. subagents, agent view, agent teams, Projects, dynamic workflows. 「who coordinates the work」가 그 기준이다([agents](https://code.claude.com/docs/en/agents) 「Choose an approach」). 「orchestrator 하나 + 작업마다 agent 하나」에 가장 가까운 것은 Projects다(public beta, claude.ai/code · 데스크톱 · 모바일. CLI에는 없다).

- **구조.** 「A project is one coordinating conversation with Claude plus the threads it starts to do the work.」 coordinator는 「takes what you send, decides what becomes a thread, and keeps track of every thread it started. It sees what threads report back, not every step they take.」([claude-projects](https://code.claude.com/docs/en/claude-projects) 「How a project is organized」)
- **routing.** 짧은 질문은 그 자리에서 답한다. 새 일은 새 thread로, 또는 「a thread already working in that area」로 보낸다. 서로 상관없는 일 여럿은 thread 여럿이 된다. 「Propose threads and wait for my go-ahead」, 「Run at most two threads at a time」, 「Reuse an existing thread for follow-ups」 같은 지시는 project memory에 저장된다. 다만 「not enforced settings」다(「Send work and read results」, 「Tune how Claude runs a project」).
- **사람이 worker로 들어가기.** thread를 열면 그 thread의 입력창이 생긴다. 「A message there goes straight to that thread, while a follow-up in the project conversation reaches it only when Claude matches the follow-up to that thread.」(「Open a thread when you need control」)
- **상태.** Overview pane이 thread를 상태별로 묶는다.

  | 묶음 | 담는 것 |
  | --- | --- |
  | Ready for review | PR이 열려 리뷰를 기다리는 thread |
  | Waiting on you | 답이나 승인이 필요한 thread, 그리고 실패한 thread |
  | Working | 아직 도는 thread |
  | Landing | 머지 대기열에 오른 thread |
  | Idle | 끝났고 기다리는 것이 없는 thread |
  | Resolved | 사람이나 Claude가 끝났다고 표시한 thread, 또는 한 주 동안 움직임이 없던 thread |

  pane을 닫아 두면 버튼에 점이 뜬다. 데스크톱 알림은 coordinator가 글을 올릴 때, thread에 오류가 날 때, 입력이 필요할 때 온다(「See what needs you in Overview」).
- **승인.** 「When a thread needs your approval, the prompt is inside that thread … If you tell Claude in the project conversation to proceed, the thread keeps waiting.」 thread는 가능하면 auto mode로 돈다(「Unblock a thread waiting on approval」).
- **context.** project instructions(16,000자까지)는 「sent to each new thread and to Claude in the project conversation」이다. project memory는 파일로 저장되고, 모든 cloud thread가 시작할 때 `MEMORY.md` index를 읽는다. 각 저장소의 `CLAUDE.md`는 따로 읽힌다. coordinator는 「works from recent messages, recent threads, and project memory rather than its full history」다(「Give a project standing context」, 「Choose models and let Claude manage context」).
- **branch · PR.** cloud thread는 저장소 기본 branch에서 새 branch를 딴다. PR은 요청이 있을 때 열고, 버그 수정 같은 구체적 변경이면 스스로 열기도 한다. 연 뒤에는 auto-fix로 CI 실패와 리뷰 댓글을 처리한다(「Review a thread's pull request」).
- **agent view**(research preview)는 내가 직접 dispatch한 local 배경 session을 한 화면에서 본다. 상태는 Working(움직임) / Needs input(노랑) / Idle / Completed(초록) / Failed(빨강) / Stopped다. 각 행의 한 줄 요약은 Haiku급 모델이 쓴다. 배경 session은 파일을 고치기 전에 `.claude/worktrees/` 아래의 git worktree로 옮겨 간다([agent-view](https://code.claude.com/docs/en/agent-view) 「Read session state」, 「Row summaries」, 「How file edits are isolated」). Projects 문서는 둘의 차이를 이렇게 적는다. agent view는 「you still start each one and give it its task yourself」(「How projects relate to other Claude Code features」).

---

## 아틀리에에 주는 선택지

결정이 아니라 고를 수 있는 것들의 목록이다. 각 항목 끝의 괄호는 그 모양을 쓰는 제품이다.

### A. 사람이 마주하는 agent의 모양

- **A1. orchestrator 하나만.** 사람은 첫 화면의 대화 하나와 주제별 곁가지에서만 말한다. 작업공간의 agent는 뒤에서 돈다. (Claude Duet, Muse)
- **A2. orchestrator + 작업공간마다 agent 하나.** orchestrator가 작업공간을 만들고 그 agent에게 일을 넘긴다. 사람은 작업공간으로 들어가 그 agent와 직접 설계하고 이어 간다. 이때 함께 정할 것이 있다.
  - 사람이 orchestrator에게 한 말이 작업공간 agent에게 언제 닿는지. Projects는 coordinator가 「맞는 thread」라고 판단할 때만 닿는다.
  - 작업공간 agent가 orchestrator에게 무엇을 보고하는지. 완료 요약, 질문, 실패.
  
  (Claude Code Projects, Orca bot + worker)
- **A3. 역할별로 오래 사는 agent 여럿 + primary 하나.** agent가 작업공간이 아니라 역할(job)에 묶인다. (Grok Bot)
- A2 안에서 작업공간 agent의 수명도 고를 것이 있다.
  - 작업공간이 active인 동안 한 agent가 설계에서 구현까지 이어 가는 길. Projects는 같은 영역의 follow-up을 기존 thread로 보낼 수 있다.
  - 단계마다 새 agent를 띄우고 spec folder로 잇는 길. Orca의 「재현 worker → 수정 worker」가 이쪽으로 읽힐 수 있으나, 문서로는 확정되지 않는다.

### B. 여러 agent의 상태를 보이는 방법

- **B1. sidebar 목록 + 주의 표시.** 작업공간 행마다 working / needs you / done / failed 표시를 단다. (Grok Bot, Orca)
- **B2. 상태별 묶음 panel.** 「Waiting on you」와 「Ready for review」를 맨 위에 둔다. (Projects Overview, agent view)
- **B3. inbox · feed.** 끝남, 질문, 승인을 시간순 한 목록에 모은다. (Orca Agents feed · Activity inbox, Duet Tasks + main thread 글)
- **B4. kanban · dashboard.** Grok Bot은 검토 끝에 뺐고, Orca는 실험으로 접었다.
- 공통으로 고를 것이 셋 있다.
  - 상태 어휘. 후보는 working / needs you(질문 · 승인 · 실패) / ready for review / done / idle이다.
  - 「사람이 필요하다」에 실패를 넣을지. Projects는 넣는다.
  - 행에 붙는 한 줄 요약을 누가 쓰는지. agent view는 작은 모델이 쓴다.

### C. orchestrator와 작업공간 agent 사이의 context

- **C1. 짧은 글만 넘긴다.** 대화 기록은 넘기지 않는다. (Claude Code cross-session messaging, Grok Bot handoff, Orca mail)
- **C2. 매번 붙는 바탕 context.** 모든 새 agent가 같은 지시문과 memory로 시작한다. 아틀리에에서는 group folder의 지시문과 작업공간의 spec folder가 이 자리에 올 수 있다. (Projects instructions + memory, Orca bot purpose + memory)
- **C3. task spec + 정해진 꼴의 완료 보고.** 한 일 · 찾은 것 · 남은 것, 바뀐 파일, 결과를 싣는다. (Orca Task + `worker_done`, Projects thread의 report back)
- **C4. 파일 · 공간을 공유한다.** (Grok Bot의 공유 computer, Projects의 Context tab) 아틀리에의 spec folder가 이 역할의 후보다.
- orchestrator가 작업공간 agent의 모든 단계를 볼지, 보고만 볼지도 고를 것이다. Projects는 보고만 본다.

### D. 위험 조작의 확인

- **D1. 승인은 그 일을 하는 agent 안에서.** orchestrator에게 「진행해」라고 해도 풀리지 않는다. (Projects)
- **D2. orchestrator가 대신 승인할 수 있는 옵션.** 사람에게도 같은 카드가 뜨고, 먼저 답한 쪽이 이긴다. (Orca)
- **D3. 대화 밖의 결정적 승인 UI.** 허락 범위(한 번 · session · task · 시간 제한 · 계속)를 구조화해 저장한다. (Muse Sentinel)
- **D4. 승인 카드 + 평이한 말의 규칙.** 「Always allow」가 규칙이 되고, 배경 일의 카드는 만료된다. (Grok Bot, Duet)
- **D5. 격리를 sandbox로 삼고 묻지 않는다.** (Orca의 기본값: worktree가 sandbox)
- 3축 조작 가운데 확인을 둘 후보도 있다. Grok Bot의 「경계를 정해 둘 행동」 목록(보내기 · 게시 · 삭제 · 덮어쓰기 · 권한 변경 · production 변경)에 대어 보면 이런 것들이다.
  - 작업공간 archive와 worktree 정리
  - 프로젝트 등록 해제
  - scope 넓히기
  - push · PR

### E. orchestrator의 자리

- **E1. 첫 화면 = orchestrator와의 대화 하나.** 지도 #663의 「첫 화면에는 bot과 작업공간만」과 맞물린다. (Duet main thread, Projects conversation)
- **E2. sidebar 맨 위에 고정된 primary 항목.** 그 아래에 작업공간 목록을 둔다. (Grok Bot primary Bot, Orca Bots 칸 아래의 worker)
- **E3. 어디서나 부르기.** 작업공간 대화 안에서 `@`로 orchestrator를 부르거나, 단축키 · palette로 부른다. (Orca `@bot`, Grok Bot ⌘K · Point and Chat)

### F. 작업이 시작되는 길

- **F1. 대화에서 orchestrator가 판단해 작업공간을 만든다.** 새로 만들지, 기존 작업공간에 넘길지, 그 자리에서 답할지 고른다. (Projects routing)
- **F2. orchestrator가 제안하고 사람이 수락한다.** (Projects Suggested threads, Duet 제안 task, Grok Bot Suggested routine)
- **F3. 폼.** 이름, scope, 시작 ref, 이슈 링크를 받는다. (Orca Create Workspace) #664의 결정(첫 release의 3축 관리는 bot 도구로)에서는 폼을 뒤로 미루는 쪽이 된다.
- **F4. 외부 이벤트.** 이슈, 일정. (Orca bot, Grok Bot routine)
- 모양이 아틀리에와 가장 가까운 것은 Orca의 Multi-Repo Project → Task Folder다. 그룹 scope 위에서 같은 branch의 worktree를 member마다 만든다. 작업공간 생성 도구가 무엇을 하는지 견줄 때 참고할 수 있다.

### G. 설정 · 관리를 대화로만 할지

- **G1. 설정 페이지를 없애고 대화로 바꾼다.** (Grok Bot 개인 Bot)
- **G2. 대화를 기본으로 하되 승인과 credential은 결정적 UI로 남긴다.** (Muse가 명시, Grok Bot · Duet도 카드 · 폼을 쓴다)
- 이 선택은 #664의 「사람용 관리 UI는 나중에」와 같은 축에 있다.
