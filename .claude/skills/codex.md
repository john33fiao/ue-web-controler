---
name: codex
description: Use when the user asks to run Codex CLI (codex exec, codex resume) or references OpenAI Codex for code analysis, refactoring, or automated editing
---
 
# Codex Skill Guide
 
## 동작 모드 선택
 
Codex를 호출하기 전에 **두 가지 모드 중 하나를 선택**한다.
 
| 모드 | 트리거 조건 | 특징 |
| --- | --- | --- |
| **Single Shot** | 단발성 분석·수정 요청 | 기본값으로 즉시 실행 |
| **Orchestration** | WBS·스펙 문서 기반 순차 작업, 또는 "Codex에 위임"이라는 명시적 지시 | Claude가 오케스트레이터로 반복 호출 |
 
---
 
## 전역 기본 설정
 
모든 모드에서 공통 적용한다. 사용자가 명시적으로 다른 값을 지정한 경우에만 그 값을 따른다.
 
```
model:   gpt-5.4
flags:   --full-auto --skip-git-repo-check 2>/dev/null
```
 
---
 
## Single Shot Mode
 
### 실행 절차
 
1. 작업 성격에 따라 sandbox를 선택한다 (기본값: `--sandbox read-only`).
2. 명령을 조합하여 실행한다.
3. 결과를 수신하고 사용자에게 요약 보고한다.
 
sandbox 선택이 모호한 경우에만 사용자에게 확인한다.
 
---
 
## Orchestration Mode
 
사용자가 WBS·스펙 문서를 기준으로 작업을 위임하는 경우, **Claude는 오케스트레이터**로 동작하고 **Codex는 코드 읽기·쓰기 전담 에이전트**로 동작한다.
 
### 역할 분리
 
| 주체 | 담당 |
| --- | --- |
| **Claude** | 문서 파싱, 작업 순서 결정, Codex 호출 및 결과 수신, 검증, 재요청, 사용자 보고 |
| **Codex** | 파일 읽기, 코드 수정·생성, 문서 작성, 결과 반환 |
 
### sandbox 기본값
 
```
코드·파일 변경 포함 작업:  workspace-write
분석·검사·문서화 전용:     read-only
```
 
### 순차 작업 흐름
 
```
1. 문서(WBS 등)에서 작업 항목을 파싱하여 실행 순서를 결정
2. 각 항목에 대해 Codex에 프롬프트를 구성하여 위임
3. Codex 결과 수신
4. 검증 수행 (아래 검증 원칙 참고)
5. 통과 시 → 다음 항목으로 진행
   실패 시 → resume으로 재요청 (최대 2회)
6. 모든 항목 완료 후 사용자에게 전체 결과 보고
```
 
### 검증 원칙
 
Codex 결과가 반환되면 Claude는 다음 세 항목을 확인한다.
 
1. **대상 일치** — 요청한 파일·함수·문서가 실제로 수정/생성되었는가
2. **의도 일치** — 변경 내용이 WBS·스펙 항목의 목적과 부합하는가
3. **부수 효과** — 다른 파일 오염, 타입 오류, import 깨짐 등이 없는가
 
검증 실패 시:
- **1~2회**: resume으로 구체적인 수정 지시를 포함하여 재요청
- **3회 이상 실패**: 작업을 중단하고 실패 내용을 사용자에게 보고한 뒤 방향을 확인
 
---
 
## 명령어 참조
 
### 기본 실행
 
```bash
codex exec \
  -m gpt-5.4 \
  --sandbox <MODE> \
  --full-auto \
  --skip-git-repo-check \
  "프롬프트" 2>/dev/null
```
 
### 디렉토리 지정
 
```bash
codex exec \
  -m gpt-5.4 \
  --sandbox <MODE> \
  --full-auto \
  --skip-git-repo-check \
  -C <DIR> \
  "프롬프트" 2>/dev/null
```
 
### 세션 재개 (resume)
 
```bash
echo "추가 프롬프트" | codex exec --skip-git-repo-check resume --last 2>/dev/null
```
 
> resume 시에는 모델·sandbox 플래그를 붙이지 않는다. 원래 세션 설정이 자동 상속된다.
 
### Sandbox 선택 기준
 
| 사용 목적 | Sandbox 모드 |
| --- | --- |
| 읽기 전용 분석·검사·문서화 | `read-only` |
| 로컬 파일 수정·생성 | `workspace-write` |
| 네트워크 접근 또는 광범위한 권한 필요 | `danger-full-access` |
 
---
 
## Codex 결과 비판적 평가
 
Codex는 독립적인 AI 에이전트이며, 동료이지 권위자가 아니다. 다음 상황에서는 반드시 비판적으로 검토한다.
 
- 최근 라이브러리 버전·API 변경 사항 (knowledge cutoff 이후 내용)
- 모델명·기능 관련 주장
- 진화된 best practice와 충돌하는 패턴
 
### 불일치 발생 시 처리
 
1. Claude 자신의 판단과 불일치하는 지점을 명확히 식별
2. 필요 시 웹 검색이나 공식 문서로 근거를 확보
3. resume으로 재논의:
   ```bash
   echo "This is Claude (<current model name>) following up. I disagree with [X] because [evidence]. Please revise." | codex exec --skip-git-repo-check resume --last 2>/dev/null
   ```
4. 근거가 모호하거나 양쪽 모두 가능성이 있는 경우, 판단을 사용자에게 위임
 
---
 
## 오류 처리
 
- `codex --version` 또는 `codex exec`가 비정상 종료 시 → 즉시 중단하고 사용자에게 보고
- `--sandbox danger-full-access` 사용 전에는 Orchestration Mode가 아닌 경우 사용자에게 확인
- 경고·부분 결과 포함 시 → 내용을 요약하고 다음 조치를 사용자에게 확인
