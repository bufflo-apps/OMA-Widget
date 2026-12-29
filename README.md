# OMA-Widget

## v3 (0.3.0) — do not build v2 or below

Light desktop widget panel (Rainmeter-style core only). Borderless panel,
no app name on the panel itself (title bar only). Bottom corner shows
`omawidget-v3 · v0.3.0`.

Widgets — each can be turned on/off and reordered (up/down buttons) in
settings; the order is saved:

- Clock / date
- Weather (Open-Meteo, no API key; type a city name in settings, default
  Seoul). Cached for 30 minutes in the settings file, so it shows instantly
  on start and only refetches when stale; the refresh button forces it.
  Only the city name you type is sent.
- CPU %, memory %, disk %, network down/up speed (1s refresh, /proc only,
  no indexing) plus a 60-second CPU/memory graph. Disk usage comes from
  the `statvfs` syscall directly — no `df` subprocess every second.
- Battery % and charging state (/sys/class/power_supply; on a desktop
  with no battery it says so instead of showing a fake number).
- Calendar (this month, today highlighted, ‹ › to move months, Today button)
- To-do list (add with Enter or the Add button, check off, delete; saved)
- Multiple memos (tabs on top, + adds, trash deletes, each has a title;
  auto-saved with a saved notice). The single v2 memo is migrated
  automatically into the first tab.

Caching, so the 1-second tick stays light: disk and battery are read at
most every 30 seconds, weather every 30 minutes, and settings are cached
in memory instead of re-reading the file on every save. Settings are
written via a temp file + rename so a crash cannot truncate memos/to-dos.

- Drag the top bar to move; position is saved and restored.
- Settings (⚙ button, right-click, or tray icon): widget on/off + order,
  weather city, opacity, size, always-on-top, click-through, lock
  position, start on login, theme (10: Black, Dark Green, Navy, Dark
  Gray, Cafe Caramel, Light Gray, Slate Blue, Beige Pink, Lavender,
  Clean White), English/Korean, reset position, quit. Saving shows
  working/done/error status.
- Click-through: clicks pass through the widget. Escape routes — opening
  settings always turns click-through off while the panel is open, and the
  tray icon always works (left-click = settings, right-click menu =
  toggle click-through / reset position / quit). You cannot get locked out.
- Lock: position cannot be dragged while locked (🔒 mark shown).
- Start on login is **off by default** and registered only when you turn it
  on in settings and save (`~/.config/autostart/omawidget.desktop`).
  Nothing auto-runs.
- Strict CSP: only the app itself and the two Open-Meteo hosts
  (api.open-meteo.com, geocoding-api.open-meteo.com) may be contacted.
- Settings: `~/.local/share/omawidget/settings.json`.
- Target: Xubuntu 24.04, KDE, X11.

## Build

```sh
./build-appimage.sh --install-deps --install
```

The build script finds cargo in `~/.cargo/bin` even when it is not on
PATH, and uses sccache when present (both printed in the build log).

Check: bottom corner shows `omawidget-v3 · v0.3.0`; reorder widgets in
settings and save; add a to-do and a second memo, restart and confirm
both are still there; weather shows the city with an updated time.

## 한국어

가벼운 바탕화면 위젯 패널입니다 (Rainmeter 대용 핵심만). 테두리 없는
패널이며 이름은 타이틀바에만 나옵니다. 하단 구석에
`omawidget-v3 · v0.3.0`이 표시됩니다. **v2 이하는 빌드하지 마세요.**

위젯은 설정에서 각각 켜고 끄고, 위/아래 버튼으로 순서를 바꿀 수
있습니다(순서 저장됨):

- 시계/날짜
- 날씨 (Open-Meteo, 키 불필요. 설정에서 도시 이름 입력, 기본 Seoul).
  30분 동안 설정 파일에 캐시돼 시작하자마자 보이고, 오래됐을 때만 다시
  가져옵니다. 새로고침 버튼으로 강제 갱신할 수 있습니다. 입력한 도시
  이름만 전송됩니다.
- CPU·메모리·디스크·네트워크 속도(1초 갱신, /proc만 읽고 인덱싱 없음)
  + 최근 60초 CPU/메모리 그래프. 디스크 사용량은 `statvfs` 시스템
  호출로 직접 읽습니다 — 1초마다 `df` 명령을 실행하지 않습니다.
- 배터리 %와 충전 상태(/sys/class/power_supply. 배터리 없는
  데스크톱에서는 가짜 숫자 대신 없다고 표시합니다).
- 달력(이번 달, 오늘 표시, ‹ ›로 달 이동, 오늘 버튼)
- 할 일 목록(Enter 또는 추가 버튼, 체크, 삭제, 저장됨)
- 메모 여러 개(위쪽 탭, + 추가, 휴지통 삭제, 제목 있음, 자동 저장+알림).
  v2의 메모 한 칸은 첫 번째 탭으로 자동 이전됩니다.

1초 갱신이 가볍도록 캐시를 씁니다: 디스크·배터리는 최대 30초에 한 번,
날씨는 30분에 한 번만 읽고, 설정은 파일 재읽기 대신 메모리에
캐시합니다. 설정 저장은 임시 파일+이름 변경 방식이라 중간에 꺼져도
메모·할 일이 잘리지 않습니다.

- 위쪽 바를 드래그해 옮기면 위치가 저장·복원됩니다.
- 설정(⚙ 버튼, 우클릭, 트레이 아이콘): 위젯 켜기/끄기+순서, 날씨 도시,
  투명도, 크기, 항상 위에 표시, 클릭 통과, 위치 잠금, 로그인 시 시작,
  테마 10종(Black, Dark Green, Navy, Dark Gray, Cafe Caramel, Light Gray,
  Slate Blue, Beige Pink, Lavender, Clean White), 영어/한국어,
  위치 초기화, 종료. 저장하면 진행 중/완료/실패 상태가 표시됩니다.
- 클릭 통과를 켜면 위젯을 통과해 클릭됩니다. 빠져나오는 법: 설정을 열면
  패널이 열려 있는 동안 클릭 통과가 자동으로 꺼지고, 트레이 아이콘은
  항상 동작합니다(왼쪽 클릭=설정, 오른쪽 클릭 메뉴=클릭 통과 전환/
  위치 초기화/종료). 갇힐 수 없습니다.
- 잠금을 켜면 드래그로 옮길 수 없고 🔒 표시가 나옵니다.
- 로그인 시 시작은 기본 꺼짐이며, 설정에서 켜고 저장해야 등록됩니다
  (`~/.config/autostart/omawidget.desktop`). 자동 실행은 없습니다.
- 엄격한 CSP: 앱 자체와 Open-Meteo 두 주소(api.open-meteo.com,
  geocoding-api.open-meteo.com)만 접속할 수 있습니다.
- 설정 파일: `~/.local/share/omawidget/settings.json`
- 대상: Xubuntu 24.04, KDE, X11.

빌드: `./build-appimage.sh --install-deps --install`
(cargo가 PATH에 없어도 `~/.cargo/bin`에서 찾고, sccache가 있으면
사용합니다. 둘 다 빌드 로그에 표시됩니다.)

확인할 것: 하단 `omawidget-v3 · v0.3.0` 표시, 설정에서 위젯 순서
바꿔 저장, 할 일과 두 번째 메모 추가 후 재시작해도 남아 있는지,
날씨에 도시와 갱신 시각이 나오는지.

omawidget-v3 · v0.3.0
