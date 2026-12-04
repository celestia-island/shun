# 배포 매니페스트 참조

배포 플로우는 애플리케이션 자신의 `Cargo.toml` 내
`[package.metadata.shun]` 테이블에서 선언합니다 — cargo-deb / cargo-wix 방식입니다.
제품 식별 정보는 `[package]`(`name`, `version`)가 기본값이며, 테이블의 나머지
항목이 배포 플로우를 사용자 지정합니다.

```toml
[package.metadata.shun]
product = "ShunDemo"                       # 기본: 패키지 이름
publisher = "celestia-island"              # ARP Publisher 필드
logo = "docs/logo.webp"                    # 셸 로고 애셋
payload = "examples/demo_payload"          # 아티팩트에 패키징할 디렉터리
main-exe = "bin/shun-demo.exe"             # payload 내 진입점

[[package.metadata.shun.attachments]]
key = "models"
title = "2D/3D model pack"
dest = "models"
[package.metadata.shun.attachments.online]
url = "https://example.test/models.shun"   # 선택 첨부 리소스(라이트 버전은 설치 시 다운로드)

[package.metadata.shun.install]            # install 타깃 (기본)
local = true                               # 등록 설치 (ARP, 제거 프로그램, 바로 가기)
portable = true                            # 휴대용 모드 (.shun-portable 마커, 레지스트리 미사용)
portable-marker = ".shun-portable"          # 휴대용 복사본에 기록되는 마커 파일 이름 (앱이 자체 마커를 감지하면 재정의)
desktop-shortcut = "ask"                   # always | never | ask(마법사 체크박스, 기본 선택; 헤드리스 실행은 ask를 바로 가기 존재 여부로 해석)
start-menu-shortcut = "always"             # always | never | ask(기본값 always, 묻는 것은 데스크톱 쪽)
scope = "ask"                              # user(기본값) | machine | ask
deep-links = ["shundemo"]                  # 앱이 소유한 URL 스킴(myapp://…)
root-dir-folder = "ShunDemo"              # 레거시 패딩 레인 전용(forbid-drive-root = false): 드라이브 루트 바로 아래에 깔리는 폴더 (D:\ → D:\ShunDemo, 기본값은 제품명)
# forbid-drive-root = true                 # 드라이브 루트 대상을 곧장 거부(기본 동작 — 「드라이브 루트 보호」 참조). false는 위의 패딩 레인을 되살림
# forbid-non-empty = true                  # 신규 설치에서 비어 있지 않은 디렉터리를 거부(기본 동작 — 「설치 위치 규칙」 참조). false는 예전의 무엇이든 허용하던 레인을 되살림
# non-empty-allowlist = ["desktop.ini", "Thumbs.db", ".DS_Store"]  # 비어 있지 않음 거부가 무시하는 찌꺼기 파일명(대소문자 구분 없음)
# [[package.metadata.shun.install.dir-rules]]  # 선언적 설치 위치 규칙(「설치 위치 규칙」 참조)
# files = ["WorldOfWarships.exe"]              # 트리거 파일 이름, 대상 디렉터리와 그 직속 하위 디렉터리의 직속 하위 항목으로 검사
# action = "block"                             # block(기본) | relocate
# message = "This folder holds the game client."  # 영어 사유, 그대로 표시
# [package.metadata.shun.install.dir-rules.message-locales]  # 마법사 로케일별 재정의(일치가 message보다 우선)
# zh-Hans = "该目录是游戏客户端。"

[package.metadata.shun.install.post-install-launch]  # 설치 후 payload 동봉 컴패니언을 한 번 실행(「설치 후 컴패니언 실행」 참조)
exe = "bin/provision.exe"                     # payload 상대 실행 파일(절대 경로 불가, payload 밖 불가)
args = ["setup", "--endpoint", "https://api.example.test"]  # 고정 argv, 인자마다 1개 항목, 셸을 거치지 않음
policy = "with-app"                        # with-app (기본값: 앱 실행과 함께 실행) | always | never

[[package.metadata.shun.install.verbs]]    # 우클릭 동사(탐색기 동사 / 데스크톱 액션)
key = "open-data"                          # 안정적인 동사 id
display = "Open data folder"               # 메뉴 텍스트
target = "data-folder"                     # data-folder | uninstall | app
# arguments = "--safe"                     # app 대상만: 추가 CLI 인수

[package.metadata.shun.webview2]           # Windows 전용
type = "skip"                              # skip | evergreen-installer | fixed-version
# path = "WebView2Runtime"                 # fixed-version 전용: 압축 해제된 런타임 폴더
# silent-install = true                    # evergreen-installer: 런타임 없는 컴퓨터에서 동봉된
                                           #   설치 관리자를 실행(기본 켜짐 — 위자드는 먼저
                                           #   동의를 묻고, 헤드리스는 조용히 실행)
# download-url = "https://…"               # evergreen-installer: 미포함 시 설치 중 Evergreen 설치
                                           #   관리자를 내려받아 실행(동봉분과 같은 동의 절차)
# download-sha256 = "…"                    # evergreen-installer + download-url: 내려받은 바이트가
                                           #   실행 전에 일치해야 하는 sha256(기본: shun에 내장된
                                           #   Microsoft 퍼머링크 고정값, 고정값 없는 URL은 거부)
# warn-missing = true                      # skip / evergreen-installer: egui 대체 화면이 시작과
                                           #   끝에 경고하고 Microsoft 공식 다운로드 페이지 링크
                                           #   제공(기본 켜짐)

[[package.metadata.shun.steps]]            # 순서가 있는 마법사 파이프라인(선택)
columns = 2              # 선택: 모드 그리드 열 수 (기본은 모드별 1열)
kind = "mode"                              # mode | scope | license | content | install
align = "center"                           # 단계별 재정의: center | start(기본은 kind에 따름)

[[package.metadata.shun.steps]]
kind = "content"
title = "Release notes"                    # content 단계는 제목을 가짐…
markdown = "notes.md"                      # …와 문서, 빌드 시 인라인

[[package.metadata.shun.steps]]
kind = "install"                           # install 단계는 정확히 하나

[package.metadata.shun.flash]              # flash 타깃 (선택)
require-removable = true                   # 이동식이 아닌 장치 거부
```

## 필드

| 필드 | 타입 | 기본값 | 의미 |
| --- | --- | --- | --- |
| `product` | string | 패키지 `name` | 제목, ARP 표시 이름, 플래시 라벨 |
| `publisher` | string | — | ARP Publisher 필드 |
| `logo` | path | — | 셸 로고 에셋(매니페스트 기준 상대 경로) |
| `payload` | path | — | 아티팩트로 패킹되는 디렉터리 |
| `main-exe` | path | — | payload 상대 진입점(바로 가기 대상) |
| `install` | table | 두 모두 켜짐 | `local` / `portable` 스위치, `portable-marker` 파일명, `desktop-shortcut` / `start-menu-shortcut` / `launch-after-install` 정책, `default-dir`(환경 변수가 전개되는 기본 위치 재정의), `verbs`, `deep-links`, `aumid`, `icon`, `forbid-drive-root`(드라이브 루트 대상 거부, 기본 켜짐 — 드라이브 루트 보호 참조), `root-dir-folder`(옵트아웃한 패딩 레인에서 드라이브 루트 아래 깔리는 폴더, 기본은 제품명), `forbid-non-empty`(신규 설치에서 비어 있지 않은 대상 거부, 기본 켜짐), `non-empty-allowlist`(비어 있지 않음 거부가 무시하는 찌꺼기 파일명), `dir-rules`(선언적 설치 위치 규칙 — 「설치 위치 규칙」 참조) |
| `install.post-install-launch` | table | 없음 | 설치 성공 후 payload 동봉 컴패니언을 한 번 실행: `exe`(payload 상대, 검증됨), `args`(고정 argv), `policy`(`with-app` / `always` / `never`) — 「설치 후 컴패니언 실행」 참조 |
| `attachments` | 테이블 배열 | 없음 | 선택적 추가 리소스(에셋 팩): `key` / `title` / `dest` / `online.url`. 라이트 빌드는 설치 시 내려받기 |
| `update` | table | 없음 | 업데이트 감시: `sources`(미러 기본 URL, 순서대로 탐색) + 첫 번째로 도달한 소스 아래에서 해석되는 `files` |
| `webview2` | table | `skip` | Windows 런타임 전략 |
| `steps` | 테이블 배열 | 기본 파이프라인 | 순서가 있는 위자드 파이프라인(`mode`/`scope`/`license`/`content`/`install`, 자유 순서. `install`은 정확히 하나) |
| `script` | table | 없음 | payload 스크립트 훅: `runner` + `hooks[]`(`phase`/`script`) — 스크립팅 설계 노트 참조 |
| `variant` | 테이블 배열 | 없음 | `shun build --variant`로 선택되는 이름 있는 빌드 구성 |
| `signing` | table | 미서명 | 빌드 산출물에 적용되는 Authenticode / codesign 프로필 |
| `license-sysl` | table | 없음 | SySL 라이선스와 공식 번역을 저장소에서 번들 |
| `msix.logo-background` | 색상 | `transparent` | 투명 MSIX 로고 아래 깔리는 플레이트 색 |
| `flash` | table | — | flash 타깃 선언 |

## 바로 가기 정책

`install.desktop-shortcut`와 `install.start-menu-shortcut`은 레인별로
해석됩니다. 위자드 화면은 확인란을 보여줍니다(기본 선택 — NSIS 관례).
헤드리스 레인(`--silent`)은 `ask`를 **존재**로 해석합니다: 이미 있는
바로 가기는 그 자리에서 갱신되고, 없는 바로 가기는 새로 만들지
않습니다. 조용한 업데이트가 사용자가 요청하지 않은 아이콘을 뿌려서는
안 됩니다 — AV/EDR 휴리스틱이 정확히 그것을 지목하고, 사용자가 지운
바로 가기는 지워진 채로 남아야 하기 때문입니다. `always` / `never`는
모든 레인에서 답을 고정합니다. 명시적인 `--shortcut-desktop` /
`--shortcut-menu` 플래그(업데이터 계약)는 모든 것보다 우선합니다.
제거는 바로 가기를 무조건 지웁니다.

## 설치 후 실행

`install.launch-after-install`는 완료 페이지 관례를 결정합니다: `ask`
(기본값)는 위자드의 확인란을 따릅니다 — NSIS의 "설치 후 실행"
토글이며, 헤드리스 실행에서는 선택된 것으로 간주합니다. 그런 토글이
없는 셸은 `always` / `never`로 고정할 수 있습니다.

설치 흐름 자체는 아무것도 실행하지 않습니다. 실행이 성공하면 셸이
`shun::targets::install::launch`를 호출합니다: 설치 디렉터리 안의
설정된 `main-exe`를 분리 상태로 띄웁니다(기다리지 않으므로 설치
프로세스는 바로 종료할 수 있습니다). 해석된
`InstallContext::launch_after_install`이 false이거나 진입점이
선언되지 않았으면 아무 일도 하지 않습니다. 선언된 진입점이 없으면
평소처럼 `MissingEntry` 오류가 납니다.

## 설치 후 컴패니언 실행

앱 옆에 **한 번만 돌리는 부트스트랩** 을 동봉하는 제품이 있습니다 — 시스템
브라우저를 열어 이 머신을 로그인시키는 게이트웨이 페어러, 활성화 도우미,
첫 실행 이전 도구 등 — 앱이 쓸모 있으려면 그것이 한 번 실행되어야
합니다. `install.post-install-launch`는 그 인계를 매니페스트에서
선언합니다. shun이 아는 것은 *payload 안 어디에* 프로그램이 있는지, *어떤
고정 인자*를 받는지, *언제 시작할지*뿐입니다.

```toml
[package.metadata.shun.install.post-install-launch]
exe = "bin/provision.exe"
args = ["setup", "--endpoint", "https://api.example.test"]
policy = "with-app"
```

- **`exe`** — payload 상대 실행 파일을 설치 디렉터리에서 해석합니다.
  선언은 **빌드 시점**에 검증됩니다: `shun build`가 `resolve_steps`를
  통해 셸의 스탬프 컨테이너를 조립하므로, 밖을 가리키는 선언은 빌드를
  실패시키고 그런 설치 관리자 산출물은 출하될 수 없습니다. 실행 시점에는
  **두 실행 지점**에서 다시 검증됩니다 — 완료 페이지 확정과 헤드리스
  경로가 무언가를 실행하기 전에 재확인하므로, 다른 경로로 실행 중인
  셸에 도달한 설정도 거부됩니다(닫힌 실패, 조용히 건너뛰지 않음). 절대
  경로, Windows 드라이브 접두사(`C:…`), UNC 접두사(`\\\\server\\share`,
  `//server/share`)는 모든 호스트에서 거부되고, `..` 성분은 상위 디렉터리
  이탈로 거부됩니다. 매니페스트는 배포 자체가 넣은 것만 지정할 수 있고,
  인터프리터나 시스템 바이너리는 결코 대상이 아닙니다.
- **`args`** — **고정 인자 벡터**로, 인자마다 1개 항목입니다. 그대로
  프로세스에 전달됩니다: 셸도, 명령줄 문자열도, 단어 분할도, 변수 확장도,
  shun의 보간도 없습니다. 셸 자체가 없으며, 실행은 이미 디코딩된 `argv`를
  넘기는 `Command`일 뿐입니다. 공백·따옴표·`$(…)`가 들어간 인자도 정확히 하나의
  인자로 도착합니다.
- **`policy`** — `with-app`(기본)는 **앱 실행과 함께** 컴패니언을
  실행합니다: 체크됨 → 앱 + 컴패니언, 체크 해제 → 둘 다 실행 안 함.
  헤드리스 경로에서는 실행하지 않습니다(앱 실행을 걸 완료 페이지가
  없습니다). `always`는 배포 성공 때마다, 헤드리스 경로와 무인 업데이트
  에서도 실행합니다. `never`는 어디서도 해제합니다.

컴패니언은 **배포가 성공할 때마다 한 번**, 완료 페이지를 확정할 때
(`apply_finish_checked` → `finish_launch_targets` /
`launch_finish_targets_checked`) 실행됩니다. 앱을 먼저, 그다음
컴패니언을 둘 다 분리해서 띄웁니다(기다리지 않으므로 설치 관리자는 곧바로
종료할 수 있습니다). 완료 페이지의 실행 결정은 **하나**이며, 컴패니언
정책이 그 결정에 접혀 들어갑니다: `with-app`은 체크박스를 따르고,
`always` / `never`는 체크박스와 무관하게 고정합니다.

찾지 못한 컴패니언은 payload 경로(`bin/provision.exe`, 절대 숨은 스테이징
표기가 아니라)를 이름으로 대는 오류로 실패하고 실행 파일 누락으로
분류됩니다 — 앱 실행이 배포되지 않은 `main-exe`에 대해 보고하는 것과
같은 `MissingExecutable` 계열, 같은 「파일을 찾을 수 없음」 안내입니다.

복구와 제거에서는 절대 실행되지 않습니다. 복구는 같은 폴더 위에 다시
풀어 놓을 뿐이며 — 다시 푸는 것은 새로운 페어링의 순간이 아닙니다 — 제거
경로에는 실행할 것이 남아 있지 않습니다. 복구 후 부트스트랩을 다시
실행해야 하는 제품은 자체 앱에서 그것을 제공하거나 `policy = "always"`를
고정합니다 — 헤드리스 경로가 배포마다 존중하는 스위치입니다.

프로그램이 무엇을 하는지는 전적으로 payload의 몫입니다. shun은 주고받은
자격 증명을 보지 못하며 프로그램이 그것으로 무엇을 하는지도 알지
못합니다.

## 드라이브 루트 보호

드라이브 루트처럼 표형 파일 시스템 루트(`D:\` 외에 `D:`, UNC 공유 루트
`\\server\share`, POSIX의 `/`도 동일)가 대상이면 페이로드가 곧바로
루트에 놓이는 일은 없습니다. 0.6.30부터 기본 동작은 그 위치를
**거부**하는 것입니다: `install.forbid-drive-root`(기본 `true`)가
공유 디렉터리 가드에서 이를 퇴출합니다 — 위자드 화면들은 경로를
인라인으로 표시하고「다음」버튼을 잠그며, 헤드리스 실행은 요란하게
실패합니다 — 루트에 배달된 페이로드는 파일을 그곳에 흩뿌리고,
제거는 디스크 전체를 쓸어버리려 들기 때문입니다.
`forbid-drive-root = false`로 돌리면 0.6.30 이전의 패딩 레인이
돌아옵니다: `InstallContext::apply_config`가 그 아래에 폴더를 한
단계 깔고(기본값은 제품명, `install.root-dir-folder`로 바꿀 수
있음), 마법사는 루트가 선택·입력된 즉시 경로 상자를 다시 씁니다.

## 디렉터리 사전 검사 훅

`check-dir` 스크립트 단계(스크립팅 설계 노트 참조)는 그와 같은
가드 안에서, 무엇이든 쓰기 전에, **신규 설치에만** 실행됩니다:
제품이 이미 설치된 디렉터리(디스크의 매니페스트나 메인 실행 파일이
있음)는 업그레이드이며 — 그 위치 결정은 설치된 순간 내려진 것이어서,
지금 다시 거부하면 조용한 업데이트가 길을 잃습니다. 훅은
`SHUN_DIR_BLOCKED`를 사람이 읽을 수 있는 이유로 설정해 위치에
거부권을 행사합니다. 마법사는 그 값을 그대로 표시하므로 스크립트는
`SHUN_LANGUAGE`로 현지화합니다. 오류를 낸 훅은 자신의 오류 텍스트와
함께 검사를 실패시킵니다. 선언적 `dir-rules` 테이블(「설치 위치
규칙」 참조)은 이 단계와 함께, 훅보다 **먼저** 실행됩니다 — 가장
구체적인 거부가 먼저 답합니다. 훅 자체는 변하지 않았습니다.

## 설치 위치 규칙

위치 가드는 하나의 형태를 공유합니다: 대상이 비어 있을수록 배포는
안전합니다. 기본 집합은 위의 드라이브 루트 거부에 **비어 있지 않음
거부**를 더한 것 — `install.forbid-non-empty`(기본 `true`)는 신규
설치가 이미 남의 파일을 담은 대상을 거부하게 합니다. 옆에 배달하면
제품끼리 얽히기 때문입니다: 업데이트의 원자적 스왑은 디렉터리 전체를
옆으로 치우고, 제거 스위프는 그 안을 훑습니다. 업그레이드(디스크의
매니페스트나 메인 실행 파일이 있음)는 언제나 통과합니다 — 그 위치
결정은 설치된 순간 내려진 것이어서, 다시 거부하면 조용한 업데이트가
길을 잃습니다. `install.forbid-non-empty = false`는 예전의 무엇이든
허용하던 레인을 되살리고, `install.non-empty-allowlist`(기본
`["desktop.ini", "Thumbs.db", ".DS_Store"]`, 대소문자 구분 없음)은
거부가 무시하는 OS 찌꺼기 파일명을 나열합니다 — 찌꺼기만 담긴
폴더는 빈 것으로 취급됩니다.

`[[package.metadata.shun.install.dir-rules]]`는 `check-dir` 훅의
데이터 주도형 형제입니다 — "이 위치는 잘못됐다"에 대한 선언적
답이며, WoWSP에서 비롯했습니다: 플레이어가 게임 클라이언트 옆에
설치했고, 업데이트 스왑이 게임 폴더 전체를 치울 뻔했기 때문입니다.

```toml
[[package.metadata.shun.install.dir-rules]]
files = ["WorldOfWarships.exe"]     # 트리거 파일 이름, 대상 디렉터리와 그 직속 하위 디렉터리의 직속 하위 항목으로 검사
action = "block"                    # block(기본) | relocate
message = "This folder holds the game client — pick another location."  # 영어 사유, 그대로 표시

[package.metadata.shun.install.dir-rules.message-locales]  # 마법사 로케일별 재정의
zh-Hans = "该目录是游戏客户端，请另选位置。"
```

- `block`(기본값)은 **신규 설치만** 거부합니다 — 이미 그곳에 살고
  있는 설치는 그 자리에서 계속 업데이트됩니다(절대 길 잃게 하지
  않는 규칙).
- `relocate`는 그 위치를 **공유하기** 위험하다고 표시합니다: 신규
  선택은 `block`처럼 거부되고, 더해 기존 설치에는 플래그가 붙습니다
  — 사일런트 레인은 그 자리 업데이트 대신 대화형 마법사로
  넘어갑니다.
- `message-locales`는 훅 스크립트 자신의 `SHUN_LANGUAGE` 분기를
  대신합니다: 일치하는 항목이 `message`보다 우선하고, `message`는
  영어 폴백입니다.

신규 설치의 가드 평가 순서 — 가장 구체적인 거부가 먼저 답합니다:
**dir-rules → check-dir 스크립트 훅 → 비어 있지 않음 거부**. 빈
경로 게이트와 드라이브 루트 거부는 그 모든 것보다 앞서 답하고,
쓰기 가능 여부는 무조건 검사됩니다. 업그레이드에서는 `relocate`
동작의 규칙만 위치에 문제를 일으킬 수 있습니다.

### 업그레이드 스왑의 안전 장치

2026-10 사고 — 게임 클라이언트와 부모 폴더를 공유하던 WoWSP
설치의 디렉터리 전체(게임 포함)가 백업 슬롯으로 개명되어 옮겨
졌고 뒤따른 백업 청소가 그것을 파괴한 — 이후, 원자적 스왑 자체에
두 개의 단단한 바닥이 놓였습니다:

- 로컬 모드 업그레이드는 shun이 한 번도 배달한 적 없는 내용을
  담은 디렉터리의 **스왑을 거부**합니다. 계산 기준은 디스크의
  매니페스트, 매니페스트 파일 자체, 휴대용 마커, 복사된
  언인스톨러, 허용 목록의 쓰레기 파일들입니다 — 재귀적으로, 모든 깊이에서. 읽을 수 없는
  디렉터리나 해석 불가능한 매니페스트도, `relocate` 규칙이 한
  단계 아래에서 찾아낸 스텁(공유 게임 루트 형태)도 모두 외래로
  셈합니다. 설치는 외래 내용을 옮겨가는 대신 명확히 실패합니다
  — 거부 때에는 자신의 스테이징 payload까지 치웁니다 — 그리고
  아래의 외래 내용 인계가 무인 업데이트에서 이 거부를 재배치
  마법사로 바꿉니다. 출구는 위의 재배치 레인이거나 다른 새 위치입니다. 휴대용
  설치는 면제입니다. 실행 파일 옆에 데이터를 두는 것이 바로 그
  모드의 설계이기 때문입니다.
- 스왑으로 밀려난 백업은 **shun이 담긴 모든 파일을 모든 깊이에서 계산할 수
  있을 때만 삭제됩니다**. 외래 내용은 제자리에 보존되고 지목하는
  경고가 나가며, 슬롯을 막은 오래된 `.shun-old`는 파괴되는 대신
  시각 찍힌 형제 이름으로 개명되고, 삭제 실패는 경고로 보고되며
  결코 조용히 삼켜지지 않습니다.

### 재배치

사일런트 레인(`--silent --dir=<이전 디렉터리>`)은 규칙을 통해
플래그가 붙은 설치를 감지하면, 자기 자신을 대화형 마법사로
`--relocate-from <이전 디렉터리>`와 함께 다시 띄웁니다(새 셸 CLI
플래그. 대화형 레인을 함의하며 `--silent`와 충돌합니다). 인계 자체는 이유를 출력하고 아무것도 설치하지 않은 채
종료 코드 `0`으로 끝납니다 — 업데이터 계약은 성공으로 보며, 사용자가
이제 마주하는 대화형 마법사가 결과를 책임집니다.

같은 인계는 규칙 없는 형태에도 답합니다: 설치 디렉터리가 shun이
한 번도 배달한 적 없는 내용을 담은 경우(위의 스왑 안전 장치
거부 — 어느 `dir-rules` 항목도 그 이웃을 지목하지 않습니다,
플레이어가 직접 넣어둔 폴더 같은 것). 사일런트 레인은 설치 앞에
매니페스트 계산을 살피므로, 스왑을 거부당할 무인 업데이트는
대신 이 마법사로 잠시 멈추고 새 폴더를 요청합니다. 대화형
위치 단계 역시 풀기 전에 같은 메시지로 그 공유 디렉터리를
거부합니다 — 다른 폴더를 고르면 나아갈 수 있고, 외래 파일은
어느 길로든 제자리에 남습니다.

알려진 제약: 완전히
비대화형 세션(사용자 데스크톱 없음)에서의 조용한 업데이트는 아무도
보지 못하는 마법사를 띄웁니다 — 그런 설치는 누군가 대화형으로
로그인할 때까지 이전 버전에 머뭅니다. 마법사는
곧바로 위치 단계에서 열리고, 이전 위치가 더 이상 유효하지 않음을
설명하는 현지화 안내가 붙으며, 플래그가 붙은 디렉터리는 빠른 선택
후보에서 제외됩니다. 새 설치가 착지한 뒤, 이전 디렉터리에서
쓸어내어지는 것은 제품 자신의 매니페스트에 나열된 파일뿐입니다 —
디스크의 매니페스트, 휴대용 마커, 복사된 제거 프로그램을 더해.
남의 파일(예컨대 호스트 게임)은 결코 건드리지 않고, 이전 디렉터리
자신은 완전히 비었을 때만 삭제됩니다. 등록(ARP, 바로 가기)은 새
위치를 따릅니다 — 스위프는 어떤 등록도 해제하지 않습니다. 마법사를
취소하면 이전 설치는 설치된 채 이전 버전에서 계속 실행됩니다 —
다만 더는 그 자리에서 조용히 업데이트되지 못합니다: 이후의 매
조용한 업데이트가 재배치 인계를 다시 일으키고, 사용자가 재배치를
마칠 때까지 마법사가 다시 열립니다. 절대 길 잃게 하지 않는 규칙은
여전히 유지됩니다 — 설치가 망가지는 일은 없고, 조용한 업데이트가
이사를 기다릴 뿐입니다.

## 설치 위치 결정

실행이 시작하는 목적지 —— 마법사의 미리 선택된 경로, 그리고 명령
줄에 `--dir`이 없을 때 헤드리스 경로의 대상 —— 는 하나의 우선
순위를 따릅니다. 제품의**등록된 설치 위치**(ARP의 `InstallLocation`,
HKLM보다 HKCU 우선)는 해당 디렉터리가 여전히 존재하는 동안 체인의
맨 앞에 서고, 이어 설정된 `install.default-dir`, 그다음 기존 후보
체인(사용자별 appdata, Program Files, 고정 디스크마다 폴더 하나)이
따릅니다. 따라서 업그레이드는 커스텀 경로 설치를 고정된 기본
위치로 이동시키는 대신 이전 버전이 이미 있던 곳에 착지하며, 명시적
`--dir`(업데이터 계약)은 여전히 모든 것에 우선합니다. 디렉터리가
더 이상 존재하지 않는 등록 위치는 무시됩니다 —— 삭제된 설치가
다음 설치를 묶어서는 안 됩니다.

## WebView2 전략

| `type` | 동반물 | 요구 사항 | 비고 |
| --- | --- | --- | --- |
| `skip` | 없음 | 시스템 WebView2 | 표준 아티팩트 |
| `evergreen-installer` | Evergreen 오프라인 설치 관리자(약 127 MB) | 설치 시 권한 상승 | 시스템 전체 런타임 등록 |
| `fixed-version` | 압축 해제된 런타임 폴더 | 없음 | 셸과 설치된 앱이 설치/휴대용 양쪽 모드에서 공유하는 사본 |

실측(2026-09, v151 x64): fixed-version 런타임은 **압축 약 293 MB /
해제 약 661 MB** — 수용된 비용으로, 다른 패커들과 같은 수준입니다.
아티팩트가 심는 사본은 **정확히 하나**: 셸은 payload의 런타임
서브트리를 `%LOCALAPPDATA%\shun\<product>\webview2`에 스테이징하고
`WEBVIEW2_BROWSER_EXECUTABLE_FOLDER`를 그곳으로 지정해 스스로
부트스트랩합니다. 해제는 해시를 인지하므로 재설치와 미리 스테이징된
파일은 다시 쓰지 않고 채택됩니다("Reusing" 진행 이벤트) — 같은
엔진의 두 번째 사본은 생기지 않습니다.

### 런타임 없는 컴퓨터의 강등

면 사다리는 런타임 부재로 죽지 않고 강등될 뿐입니다. 사다리가
해석되기 전에 셸은 로더 자신의 판정(`wry::webview_version()`,
tauri가 webview 생성 전에 거는 것과 같은 게이트)으로 런타임을
탐색하므로, 망가진 레지스트리 잔해가 webview 면을 tauri의 영어
"Could not find the WebView2 Runtime" 상자로 보내는 일은 이제
없습니다:

- `evergreen-installer` + `silent-install`(기본 `true`): 런타임
  획득은 설치 단계에 있습니다 — 초기화는 동봉된 설치 관리자(payload의
  `webview2/` 접두사에서 발견)를 사용자별 캐시로 디코드·스테이징할
  뿐입니다. 사다리 해석 전에는 아무것도 설치하지 않습니다. 위자드
  실행은 먼저 동의 확인에 멈추고("런타임 설치 / 건너뛰고 본체만"),
  승인된 경우에만 획득을 수행합니다 — 설치 관리자는 자기 창으로
  보이게 돌고, 매니페스트가 요구하면 UAC를 거칩니다. 헤드리스
  트랙은 `silent-install`을 동의로 삼아 `/silent /install`로 조용히
  실행합니다. 획득이 성공하면 머신이 그 자리에서 업그레이드되고
  로더가 사용 가능한 런타임을 보고합니다.
- 설치 관리자를 동봉하지 않지만 `download-url`을 선언한 빌드는 같은
  설치 단계 획득 안에서, 같은 동의 뒤에 Evergreen 설치 관리자를 그
  URL에서 내려받습니다(헤드리스는 `silent-install` 노브 그대로) —
  lite 맛은 자기 payload가 아니라 네트워크로 머신을 업그레이드합니다.
  느리거나 끊긴 네트워크가 첫 UI를 막는 일은 결코 없습니다: 획득은
  설치 흐름 안에서 일어나고, 강등 배너가 런타임이 오고 있다고
  말합니다.
- 다운로드는 실행 전에 반드시 다이제스트 검증을 거칩니다. 매니페스트의
  `download-sha256`이 있으면 그것을, 없으면 shun에 내장된 문서화된
  Evergreen 퍼머링크 고정값을 씁니다. 둘 다 없는 URL은 거부되어
  아무것도 실행되지 않고, 설치 로그에 기대값과 실제 값이 남으며
  런타임은 '없음'으로 보고됩니다. 상류의 퍼머링크 갱신은 큰 실패로
  드러나며, '도착한 것을 실행'하는 조용한 폴백은 결코 일어나지
  않습니다.
- 결과와 무관하게 런타임이 없는 머신은 egui 면에 떨어집니다.
  `warn-missing`(기본 `true`)이고 설치 관리자를 동봉하지 않은 경우
  그 면은 위자드 시작과 끝에 한 번씩 경고하고 Microsoft 공식
  WebView2 다운로드 페이지 링크를 넣습니다. 두 노브 모두 제품별로
  끌 수 있습니다:

```toml
[package.metadata.shun.webview2]
type = "evergreen-installer"
silent-install = false                  # 동봉된 설치 관리자를 자동 실행하지 않음
warn-missing = false                    # 경고 배너 없이 조용히 강등
```

알아둘 상류 제한: tauri의 런타임 게이트는
`WEBVIEW2_BROWSER_EXECUTABLE_FOLDER`를 읽지 않으므로, fixed-version
뿐(Evergreen 미설치)인 머신은 webview 생성이 가능했어도 egui 면에
떨어집니다 — 셸은 반드시 렌더링되는 면을 우선합니다.

## MSIX 로고 플레이트

Windows는 `BackgroundColor="transparent"`를 무시하는 모든 표면에서
패키지 데스크톱 앱의 로고를 기본 시스템 블루(`#0078D7`) 위에
깝니다 — App Installer 대화상자도 그중 하나입니다.
`msix.logo-background`는 `#RRGGBB` 색을 받습니다: shun CLI가 투명
로고를 그 색에 합성해 패키지 에셋으로 만들고 `BackgroundColor`로
선언합니다. 브랜드가 모든 표면의 플레이트 색을 직접 정합니다:

```toml
[package.metadata.shun.msix]
# identity-name / publisher / display-name / executable ...
logo-background = "#0F172A"
```

## 오프라인 셸

설치 셸은 hikari webview UI에 더해 egui 폴백 UI를 내장합니다. 같은
매니페스트와 payload로 구동되고(하나의 흐름, 세 개의 렌더러), 이펙트를
그리지 않으며, Windows에서 WebView2가 없을 때(배너가 없는 환경을
명시합니다) 또는 수동 강제 시 선택됩니다:

```bash
shun-installer --no-webview   # 같은 위자드, 오프라인 렌더러(--fallback은 이전 표기)
```

두 UI 모두 오프라인 스크린샷을 지원합니다 — 창 내용을 `PrintWindow`로
캡처하고(데스크톱 자동화 없음), 저장 후 프로세스가 종료됩니다:

```bash
shun-installer --screenshot=ui.png                 # hikari(webview) UI
shun-installer --no-webview --screenshot=ui.png    # egui 오프라인 UI
```

## 셸 UI

`[package.metadata.shun.shell]`(독립 문서에서는 `shell` 키)이 런타임 셸을
구성합니다:

```toml
[shell]
timeline = "left"          # top (상단 가로) | left (좌측 세로)
log-level = "all"          # all(기본값) | files | scripts | off
log-order = "newest"      # newest(기본값, 최신이 위) | oldest(끝에 추가)
language = "auto"          # auto | en | zh-Hans | zh-Hant | ja | ko | fr | ru | es | de | pt
faces = ["webview", "egui", "tui"]  # 이 제품 셸이 제공할 수 있는 화면(기본: 세 가지 모두)
silent-progress = false   # --silent 실행에 수동 진행 창 표시(기본 꺼짐)
guides = "embedded"      # embedded(기본, 앱 내 문서) | online(공식 페이지 바로 열기)

[shell.theme]
mode = "system"            # system | light | dark
accent = [34, 211, 238]    # RGB 채널 — --color-primary 대체
```

`shell.faces`는 이 제품의 셸이 제공할 수 있는 화면 — `webview` /
`egui` / `tui` — 을 제한합니다. 생략하면 세 가지 모두. 헤드리스
CLI 화면(`--silent`, ARP 제거 문자열)은 기반이라 비활성화할 수
없습니다. 비활성화된 화면을 요청하면 오류가 나고, 자동 선택은
비활성화된 화면을 건너뜁니다.

`shell.silent-progress`는 헤드리스 경로에 수동 진행 창을 더합니다. `--silent` 실행은 stdout이 말하는 내용(현재 단계, 있는 경우 백분율)을 그대로 보여 주는 작은 항상 위 창도 렌더링합니다 — 페이지도 클릭도 없고 stdout은 그대로입니다. 업데이터가 무인으로 설치 관리자를 띄우는 제품을 위한 것입니다. 느린 머신에서 “아무 일도 없다”로 읽히지 않아, 교환 중인 디렉터리에 이전 빌드를 실행하는 일도 사라집니다. 이 작은 창은 셸 자체의 디자인 언어를 따릅니다. 우선 webview 레인이 렌더링합니다 — 무인 업데이트가 일어나는 머신은 정의상 이미 WebView2를 갖고 있습니다(교체되는 앱이 그것을 필요로 했으므로) — 사용자 지정 제목 표시줄, 테마 토큰, 현지화 문안과 함께입니다. webview 레인이 뜨지 못할 때(런타임 누락, face 비활성화, 명시적 `--no-webview`)는 같은 모양의 egui 창이 이어받습니다. 데스크톱이 없는 세션(서비스, CI)은 조용히 콘솔 전용으로 남습니다.

`shell.guides`는 분류된 실패를 각 셸 화면이 어떻게 설명할지 정합니다. `embedded`(기본)는 해당 실패에 맞는 짧은 문서를 앱 안에서 열어 보여 줍니다 — 문서는 설치 관리자에 함께 들어가고, 창 하단에 공식 페이지 링크가 붙습니다. `online`은 문서를 앱 안에서 열지 않고, 도움말 동작이 공식 페이지를 바로 엽니다. Windows에서는 Microsoft 설명, macOS에서는 Apple 설명, Linux에서는 실행 중인 배포판의 문서입니다. 배포물 크기가 우선이거나 공식 페이지로 안내하고 싶은 제품은 `online`을 고르세요.
### 위자드 언어

위자드는 **첫 단계**에서 언어를 묻습니다. 지원하는 10개 로캘을 각각
자국어 레이블(English, 简体中文, 일본어, ...)로 나열한 선택기입니다.
언어를 바꾸면 UI 문자열과 라이선스 문서가 즉시 다시 렌더링되고
(동의 문서는 `license-locales` / `locale-paths`에 따라 선택한 로캘의
것으로 바뀜), 선택은 사용자별 기본 파일에 기억되어 다음 실행에도
이어집니다(`<로컬 앱 데이터>/<제품>/installer-prefs.json`, 예:
`%LOCALAPPDATA%\ShunDemo\installer-prefs.json`에
`{ "language": "zh-Hans" }`). 휴대용 실행에서는 선택이 메모리에만
유지됩니다. 휴대용 복사본은 시스템 상태를 전혀 쓰지 않습니다.
`shell.language`는 설정 고정값으로 남지만, 기억된 선택이 이를
덮고, 그다음은 시스템 로캘을 따릅니다.

선택한 언어는 설치 흐름으로도 전달됩니다. payload 스크립트에는
`SHUN_LANGUAGE` 환경 변수로 전달되고, 디스크의 설치 매니페스트에도
기록되어(복구/업데이트 패스에서 참조) 나중에 확인할 수 있습니다.
설치된 애플리케이션 자체 설정에 무엇을 쓸지는 payload 스크립트의
몫입니다 — shun은 사실만 내보냅니다.

## payload 공급원

`[package.metadata.shun.source]`가 설치 시점의 payload 공급원을 선택합니다:

```toml
[source]
type = "embedded"          # payload 아카이브는 설치 본체에 내장
```

```toml
[source]
type = "online"            # 설치 프로그램이 payload를 직접 다운로드
url = "https://github.com/<org>/<repo>/releases/latest/download/ShunDemo.shun"
```

온라인 설치 관리자는 **다운로드 → 압축 해제 → 검증**을 한 번의 패스로
수행합니다: 도착하는 바이트는 매니페스트대로 검증되고, 진행 이벤트는 다운로드와
압축 해제 두 페이즈를 동시에 보고합니다(다층 진행률). `url`을 릴리스 피드
(GitHub Releases 또는 임의 HTTP 호스트)로 지정하면 새 패키지를 게시하는 것만으로
설치 관리자가 업데이트됩니다.

## 업데이트 감시

`[package.metadata.shun.update]`(독립 문서에서는 `update` 키)는 셸이
업데이트를 탐색할 미러 소스와 그 아래에서 해석되는 파일을 선언합니다:

```toml
[update]
sources = [                                # 미러 기본 URL, 순서대로 시도
  "https://mirror.example.test/shun-demo",
  "https://releases.example.test/shun-demo",
]
files = ["latest", "app-setup.exe"]
```

실행 시 셸은 `shun::update::resolve`를 호출합니다: 각 소스에 짧은
탐색(첫 파일에 대한 단순 GET, 10초 시간 제한)을 하고, 처음 `200`을
응답한 소스가 그 회 전체에서 이기며, 선언된 각 파일은 이긴 소스 아래
URL(`<source>/<file>`)로 해석됩니다. 도달 불가·비 200 소스는 경고로
건너뛰고, 아무도 응답하지 않으면 아무것도 해석되지 않습니다. 이후
셸이 해석된 URL을 스스로 가져옵니다 — `latest` 버전 표기는 텍스트로
(`fetch_text`), 산출물 다운로드는 온라인 payload 파이프라인
(`OnlinePayload`: 다운로드 → 해제 → 검증)을 거칩니다.

## 빌드 변형

`[[package.metadata.shun.variant]]`(단수 — 테이블 배열 관용구)는
`shun build --variant <name>` 플래그로 선택되는 이름 있는 산출물
구성을 선언합니다 — 설치 관리자 매트릭스의 축입니다(아키텍처와 OS는
`--target`에서, 리소스 팩은 payload 디렉터리를 탑니다):

```toml
[[package.metadata.shun.variant]]
name = "lite"                        # id + 산출물 이름 접미사
payload = "payload-lite"             # payload 디렉터리 재정의
faces = ["egui", "tui"]              # 이 변형 셸의 화면 재정의

[package.metadata.shun.variant.env]  # 셸의 cargo 빌드에 전달
SHUN_FLAVOR = "lite"                 # (build.rs 포함) — 맛 표식
```

변형 적용은 payload 디렉터리와 셸의 화면 목록을 바꿉니다. `env`는
셸 빌드에 전달되어 맛이 표식을 심을 수 있습니다. 알 수 없는 이름은
오류입니다.


## 사전 빌드 셸

`shun build`는 기본적으로 설치 관리자 셸을 소스에서 컴파일합니다.
GENERIC 프리셋은 이 결합을 끊습니다: shun 자체 릴리스는 태그마다
제품 중립적인 셸을 게시하고, `shun build --shell <exe>`가 컴파일 없이
그것을 어떤 제품의 설치 관리자로도 바꿉니다:

```bash
SHUN_SHELL_PRESET=generic cargo build --release -p shun_installer   # shun 태그마다 한 번
shun build --manifest shun.toml --variant lite --shell shun-installer-windows-x64.exe
```

스탬프된 exe는 제품의 매니페스트(설정, 마법사 단계, 로케일별 라이선스
문서, 로고, 페이로드)를 sha256으로 검증되는 덧붙임 컨테이너에 담아
파일 끝에 싣습니다(형식은 `shun::stamp` 모듈 문서에 규정). Windows
버전 리소스와 아이콘은 OS 자체 리소스 편집기로 제품 신원에 맞게
수정됩니다. 셸 런타임은 컴파일 시점 임베드보다 컨테이너를 우선하므로
소스 빌드 레인은 그대로 동작합니다. `--shell`은 `--shell-src` 및
`--target`과 함께 쓸 수 없습니다.

소비자 릴리스 작업은 고정된 shun 태그의 릴리스에 게시된 셸 자산을
다운로드하고(`.sha256` 사이드카 검증) 스탬프합니다 — 셸 컴파일이 모든
릴리스에서 사라집니다. 소스 빌드 레인은 셸 핫픽스용 폴백으로 남습니다.
셸 바이너리와 `shun` CLI는 같은 릴리스에서 가져오세요: 컨테이너 형식은
리비전을 실어 다니며, 불일치는 빌드가 큰소리로 실패하게 만듭니다.

Authenticode 서명은 스탬핑 이후에 이루어집니다: 인증서가 트레일러 뒤에 놓이며, 셸은 그것을 건너뛰어 트레일러를 찾습니다.
## 코드 서명

`[package.metadata.shun.signing]`은 빌드 산출물의 서명을 설정합니다 —
`shun build`는 실행 끝에 설치 관리자에 서명하고 `shun sign`은 개별
파일에 서명합니다(둘 다 `--no-sign`으로 건너뜀). 미선언 = 미서명
산출물이며 로컬 테스트에 문제없습니다:

```toml
[package.metadata.shun.signing.windows]   # signtool을 통한 Authenticode
enabled = true
thumbprint = "<인증서 지문>"               # 사용자/머신 저장소에서 선택(/sha1)
# timestamp-url = "http://timestamp.digicert.com"   # RFC 3161(/tr, 기본값)

[package.metadata.shun.signing.macos]     # codesign
enabled = true
identity = "<서명 아이덴티티>"
```

## 라이선스와 사용자 지정 단계

```toml
license = "docs/LICENSE.md"                # markdown, 라이선스 단계에서 렌더링

[license-locales]                          # 로캘별 라이선스 재정의
ko = "docs/LICENSE.ko.md"
en = "docs/LICENSE.en.md"

[[licenses]]                               # 추가 라이선스 문서
title = "Copyright notice"                 # 선택: 본문 위 표제
path = "NOTICE.md"                         # markdown, 매니페스트 기준 상대 경로
[licenses.locale-paths]                    # 이 문서의 로캘별 재정의
ko = "NOTICE.ko.md"

[[custom-steps]]                           # markdown 콘텐츠 단계 주입
key = "whats-new"
after = "license"
title = "What's New"
markdown = "docs/whats-new.md"
```

`license` + `license-locales`는 단일 문서용 축약 표기입니다. 테이블
배열 `licenses`는 문서를 추가로 선언하며, 각 문서는 선택적 `title`과
자체 `locale-paths`를 가질 수 있습니다. 둘은 결합됩니다. 축약 문서가
먼저 오고 그다음 선언 순서대로 배열이 이어집니다. 일치하는 로캘 경로
(`license-locales` 또는 `locale-paths`)는 기본 문서보다 우선합니다.
라이선스 단계는 문서를 한 번에 하나씩 표시하며, 여러 문서가 확인되면
이전/다음 페이저로 넘깁니다. 동의 체크박스 하나가 모든 문서를 대상으로
합니다. 확인된 JSON에서 각 문서는 `licenses`(title + body)로 전달되고,
기존 `body` 문자열은 모든 본문을 구분선으로 연결한 값이므로 `body`만
읽는 렌더러도 계약 전문을 그대로 표시합니다.

UI에는 10개 로캘(`en`, `zh-Hans`, `zh-Hant`, `ja`, `ko`, `fr`, `ru`, `es`,
`de`, `pt`)의
기본 문구가 포함되어 있습니다. `shell.language = "auto"`는 시스템을 따르고,
고정 로캘을 지정하면 그 값으로 고정됩니다. 로캘별 라이선스 재정의로
현지화된 계약서도 지원합니다.

## SySL 저장소에서 라이선스 가져오기

`[package.metadata.shun.license-sysl]`은 빌드 시 라이선스 자체
저장소에서 Synthetic Source License와 공식 번역을 번들합니다
(`online` feature 필요) — 라이선스 파일을 저장소에 넣어두지 않고도
위자드가 사용자 언어로 계약을 보여줍니다:

```toml
[package.metadata.shun.license-sysl]
repo = "celestia-island/sysl"        # 기본값
branch = "main"                      # 기본값
locales = ["zh-Hans", "ja"]          # 번들할 번역(루트 영어는 항상 번들)
```

로캘 태그는 sysl 저장소의 i18n 디렉터리에 대응합니다(`zh-Hans` →
`zhs`, `zh-Hant` → `zht`. `ja`/`ko`/`fr`/`ru`/`es`/`de`/`pt`/`ar`은
직접). 번들된 문서는 다른 라이선스 문서처럼 라이선스 단계에
렌더링됩니다.

## 스크립트 훅

`[package.metadata.shun.script]`는 payload 상대 경로의 러너 스크립트를
선언하고, 배포 흐름이 단계 경계에서 실행합니다. 제품당 러너 하나 —
현재 마운트된 것은 `duckscript`(내장 인터프리터)뿐입니다:

```toml
[package.metadata.shun.script]
runner = "duckscript"

[[package.metadata.shun.script.hooks]]
phase = "post-install"               # prepare | post-install | pre-uninstall
script = "scripts/post_install.ds"   # payload 상대 경로, payload와 함께 패킹
```

실패한 훅은 흐름을 실패시킵니다. 전체 계약 — 단계, 훅이 보는 환경
(`SHUN_LANGUAGE` 포함), 예제 — 은 [스크립팅 설계 노트](../design/scripting.md)에
있습니다.

## 검증된 다운로드와 다이제스트 sidecar

전체 아티팩트를 날받는 업데이트 클라이언트는 `shun::update::fetch_verified(url, expected_sha256, destination)`를 사용할 수 있습니다. 고정 크기 버퍼로 스트리밍하며, HTTP 200 응답 전체가 호출자가 제공한 소문자 SHA-256과 일치할 때만 대상을 교체합니다. 다른 상태 코드(206 포함), 전송 절단, I/O 오류, 잘못된 핀, 다이제스트 불일치가 발생하면 기존 대상을 그대로 두고 임시 파일을 삭제합니다. 핀은 이전 클라이언트의 정적 설정이 아니라 서명된 릴리스 매니페스트에서 가져옵니다.

`shun build`는 최종 서명 후 설치 프로그램과 `.shun` 패키지 옆에 `<artifact>.sha256`을 기록합니다. 본문은 `sha256sum` 형식인 `<소문자 hex>  <파일명>` + `\n`(공백 2개와 LF 1개)입니다. 다운로드 디렉터리에서 `sha256sum -c <artifact>.sha256`으로 검증하세요. 이는 업데이트 채널의 무결성 원시 기능이며, 모든 제품에 무인 자동 업데이트가 이미 있다는 뜻은 아닙니다.
