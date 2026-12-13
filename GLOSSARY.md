# 아틀리에

개인용 macOS 앱. 내 코드 저장소들과 그 위에서 하는 작업을 에이전트와 대화하며 다룬다.

세 축의 이름만 한국어로 쓰고, 나머지 기술 용어는 번역하지 않고 영어 그대로 쓴다.

## Language

### 세 축

**프로젝트** (Project):
이 Mac에 있는 git 저장소 루트 하나를 아틀리에에 등록한 것. 이름, 경로, 기본 branch, 설명을 가진다.
_Avoid_: repo, 하위 폴더 프로젝트

**프로젝트 그룹** (ProjectGroup):
여러 프로젝트를 묶고, 그 묶음이 함께 쓰는 에이전트 설정을 제 group folder에서 관리하는 주체. 한 프로젝트는 여러 그룹에 들 수도, 어느 그룹에도 들지 않을 수도 있다.
_Avoid_: Space, Service, 서비스

**작업공간** (Workspace):
scope 하나 위에서 하는 작업 하나. 모든 worktree에 같은 branch 이름 하나, 필요한 프로젝트마다 worktree 하나, spec folder 하나, history 하나로 이루어진다. active이거나 archived이다.
_Avoid_: Work, 작업, 워크스페이스, 작업 공간

### 작업공간을 이루는 것

**scope**:
작업공간이 딛고 선 프로젝트 그룹 하나 또는 프로젝트 하나. scope 안의 프로젝트는 에이전트가 읽을 수 있고, 에이전트 설정은 scope에서 실린다. 프로젝트에서 그 프로젝트를 담은 그룹으로 넓힐 수만 있다.
_Avoid_: background, 바탕, base, anchor

**group folder**:
프로젝트 그룹이 함께 쓰는 에이전트 설정(지시문, skill, MCP 설정, subagent와 command, 지식 문서)을 두는 폴더. 프로젝트 저장소의 에이전트 설정과 구조는 같고, 내용은 그룹의 것이다.
_Avoid_: 그룹 폴더

**spec folder**:
작업공간 하나의 작업 문서(spec, 인계 문서, 메모)를 두는 폴더.
_Avoid_: 스펙 폴더, spec dir, 문서 폴더

**history**:
작업공간에 일어난 일의 기록. 작업공간 자체의 변화(만들기, 프로젝트 더하고 빼기, scope 넓히기, archive와 reopen)와 그 안에서 일어난 git 작업(commit, push, PR)을 담는다.
_Avoid_: 작업 이력, log, timeline

**scope snapshot**:
archive하는 순간 scope의 구조를 적은 기록: scope의 종류와 이름, 그룹이었다면 그때의 프로젝트 목록과 경로, worktree가 있던 프로젝트, group folder가 git 저장소면 그 commit. group folder의 내용은 담지 않는다.
_Avoid_: 백업, scope 사본

### 작업공간의 수명

**archive**:
작업공간의 worktree를 치우고 컨텍스트만 남기는 일. history, 대화 기록, spec folder, 프로젝트마다 마지막 branch와 commit, 그 순간 scope의 구조(scope snapshot)가 남는다.
_Avoid_: 보관, done, 완료

**reopen**:
archived 작업공간의 worktree를 기록된 branch에서 다시 세우는 일. branch가 사라졌으면 기록된 commit에서 세운다.
_Avoid_: 다시 열기, restore, unarchive

**pin**:
작업공간에 붙이는 "지금 이게 중요하다"는 표시.
_Avoid_: 고정, star, favorite
