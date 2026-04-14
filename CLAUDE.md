# 프로젝트 지침

## 사용 가능한 스킬

이 저장소에는 다음 세 가지 프로젝트 전용 스킬이 `.claude/skills/`에 설치되어 있습니다.

| 스킬 | 슬래시 명령 | 용도 |
|------|------------|------|
| **rtd-before** | `/rtd-before` | 구현 전 사전 게이트 — 범위·DoD·테스트 전략·롤백 경로 정리 |
| **rtd-after** | `/rtd-after` | 구현 후 사후 게이트 — 버그·보안·회귀·정리·READY 판정 |
| **codex** | `/codex` | Codex CLI 위임 — Single Shot 및 Orchestration 모드 |

### 권장 워크플로

1. 작업 시작 전: `/rtd-before` 로 계획·범위·DoD를 확정
2. 구현 중 필요 시: `/codex` 로 Codex에 코드 읽기·수정 위임
3. 구현 완료 후: `/rtd-after` 로 품질 검토 및 READY 판정

## 저장소 전제

- API 의미를 건드리는 작업은 `docs/API_Doc.md`를 기준 문서로 사용한다. `openapi.yaml`은 파생 문서이므로 충돌 시 `docs/API_Doc.md`를 우선한다.
- 이 PoC는 read-only 범위를 벗어나지 않는다. 쓰기/수정/삭제 MCP 도구는 계획에 포함하지 않는다.
- 문서 변경은 한국어 스타일을 유지한다.
