# 아틀리에

개인용 macOS 앱. 내 코드 저장소들과 그 위에서 하는 작업을 agent와 대화하며 다룬다.

두 축의 이름만 한국어로 쓰고, 나머지 기술 용어는 번역하지 않고 영어 그대로 쓴다.

## Language

### 두 축

**프로젝트** (Project):
함께 다루는 repo들과, 그 repo들이 함께 쓰는 agent 설정과 지식을 묶은 단위. home repo 하나와 repo 여럿을 가지며, repo가 하나뿐일 수도 있다.
_Avoid_: 프로젝트 그룹, ProjectGroup, 그룹, Space, Service, 서비스

**작업공간** (Workspace):
프로젝트 하나 위에서 하는 작업 하나. 작업공간의 branch 하나와 필요한 repo마다 그 branch의 worktree 하나, spec folder 하나, history 하나로 이루어진다. sub agent가 쓰는 sub-branch가 작업공간의 branch에서 갈라진다. active이거나 archived이다.
_Avoid_: Work, 작업, 워크스페이스, 작업 공간

### 프로젝트를 이루는 것

**repo**:
이 Mac에 있는 git 저장소 루트 하나를 프로젝트에 등록한 것. 이름, 경로, 기본 branch, 설명을 가진다. 한 repo는 여러 프로젝트에 들 수 있다. 작업공간의 agent는 그 프로젝트의 repo를 모두 읽을 수 있고, 쓰기는 worktree에서 한다.
_Avoid_: 프로젝트, 하위 폴더

**home repo**:
프로젝트가 함께 쓰는 agent 설정(지시문, skill, MCP 설정, subagent와 command, 지식 문서)을 두는 git 저장소. 프로젝트마다 하나다. repo 하나에만 맞는 설정은 그 repo에 남는다. 작업공간 밖의 자리인 home과는 다른 것이다.
_Avoid_: group folder, 그룹 폴더, home

### agent와 Runtime

**agent**:
말을 거는 상대. 대화 하나와, 그 대화를 이어 가는 Runtime 세션으로 이루어진다. 정체는 대화에 있어서, Runtime 세션이 다시 떠도 같은 agent다.
_Avoid_: bot, 봇, 에이전트, 세션, Thread, 채팅

**Runtime**:
agent를 돌리는 프로그램. ACP Registry에 있거나 사람이 직접 등록한 것으로, Claude Code, Codex 등이 있다. ACP 규격은 이것을 agent라 부른다.
_Avoid_: 하네스, 엔진, ACP agent

**agent definition**:
spawn할 때 고르는 agent의 정의. 이름, Runtime, 모델, 지시문을 담는다. 사용자 전역 것은 `reviewer`, 프로젝트 것은 `payments:reviewer`처럼 프로젝트 이름을 앞에 붙여 부른다. 평소 말의 "reviewer agent"는 이 정의로 spawn한 agent다.
_Avoid_: role, persona, preset, profile

### agent의 자리

**home**:
작업공간 밖의 자리. 첫 화면에 보이며, agent가 여럿 있을 수 있다. 작업공간 없이 그냥 대화하는 agent도 여기에 있다.
_Avoid_: 첫 화면, 로비, 메인

**home agent**:
home에 있는 agent, 곧 어느 작업공간에도 들지 않은 agent. 사람이 끝낼 때까지 home에 남고, 작업공간으로 move하면 그 작업공간의 main agent가 된다.
_Avoid_: bot, 첫 화면 agent, 오케스트레이터

**move**:
agent가 대화째 다른 자리로 옮겨 가는 일. home에서 작업공간으로 간다.
_Avoid_: 이동, 넘기기, attach

**spawn**:
새 agent를 띄우는 일. 작업공간을 만들며 띄울 때는 spec folder에 인계 문서를 남긴다.
_Avoid_: 띄우기, 생성, launch

### 작업공간 안의 agent

**main agent**:
작업공간에서 사람이 마주하는 agent. 작업공간마다 하나이고, 작업공간의 branch에 쓴다.
_Avoid_: lead, 대표 agent, owner

**sub agent**:
작업공간 안에서 main agent나 사람이 spawn한 agent. 코드를 쓰면 자기 sub-branch에서 쓰고, 읽기만 하면 작업공간의 worktree를 읽는다. Runtime이 원래 가진 subagent와는 다른 것이다.
_Avoid_: helper, worker, 보조 agent, subagent

### agent의 상태

**working**:
agent의 턴이 도는 상태.
_Avoid_: 작업 중, busy, running

**needs you**:
사람이 답해야 agent가 움직이는 상태. 질문, 권한 요청, 실패(Runtime이 죽음, 로그인 필요, 턴 오류)가 여기에 든다.
_Avoid_: waiting, blocked, 대기, 막힘

**idle**:
턴이 끝나 다음 말을 기다리는 상태.
_Avoid_: done, 끝남, 완료

### 작업공간을 이루는 것

**sub-branch**:
작업공간의 branch에서 갈라져 sub agent 하나가 따로 쓰는 branch. 일이 끝나면 작업공간의 branch로 merge된다.
_Avoid_: 서브 브랜치, 하위 branch, child branch

**spec folder**:
작업공간 하나의 작업 문서(spec, 인계 문서, 메모)를 두는 폴더.
_Avoid_: 스펙 폴더, spec dir, 문서 폴더

**history**:
작업공간에 일어난 일의 기록. 작업공간 자체의 변화(만들기, repo 더하고 빼기, archive와 reopen)와 그 안에서 일어난 git 작업(commit, push, PR)을 담는다.
_Avoid_: 작업 이력, log, timeline

**project snapshot**:
archive하는 순간 프로젝트의 구조를 적은 기록: 프로젝트의 이름, 그때의 repo 목록과 경로, worktree가 있던 repo, home repo의 commit. home repo의 내용은 담지 않는다.
_Avoid_: scope snapshot, 백업, 프로젝트 사본

### 작업공간의 수명

**archive**:
작업공간의 worktree를 치우고 컨텍스트만 남기는 일. history, 대화 기록, spec folder, repo마다 마지막 branch와 commit, 그 순간 프로젝트의 구조(project snapshot)가 남는다.
_Avoid_: 보관, done, 완료

**reopen**:
archived 작업공간의 worktree를 기록된 branch에서 다시 세우는 일. branch가 사라졌으면 기록된 commit에서 세운다.
_Avoid_: 다시 열기, restore, unarchive

**pin**:
작업공간에 붙이는 "지금 이게 중요하다"는 표시.
_Avoid_: 고정, star, favorite
