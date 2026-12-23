# OMA-Widget

## v1 (0.2.0) — first release

Light desktop widget panel (Rainmeter-style core only). Borderless panel,
no app name on the panel itself (title bar only).

- Widgets, each can be turned on/off in settings:
  - Clock / date
  - CPU %, memory %, disk %, network down/up speed (1s refresh, /proc only,
    no indexing, stays light)
  - Calendar (this month, today highlighted, ‹ › to move months)
  - One memo pad (auto-saved, with a saved notice)
- Drag the top bar to move; position is saved and restored.
- Settings (⚙ button, right-click, or tray icon): widget on/off, opacity,
  size, always-on-top, click-through, lock position, start on login,
  theme (10: Black, Dark Green, Navy, Dark Gray, Cafe Caramel, Light Gray,
  Slate Blue, Beige Pink, Lavender, Clean White), English/Korean,
  reset position, quit. Saving shows working/done/error status.
- Click-through: clicks pass through the widget. Escape routes — opening
  settings always turns click-through off while the panel is open, and the
  tray icon always works (left-click = settings, right-click menu =
  toggle click-through / reset position / quit). You cannot get locked out.
- Lock: position cannot be dragged while locked (🔒 mark shown).
- Start on login is **off by default** and registered only when you turn it
  on in settings and save (`~/.config/autostart/omawidget.desktop`).
  Nothing auto-runs.
- Settings: `~/.local/share/omawidget/settings.json`.
- Target: Xubuntu 24.04, KDE, X11.

## Build

```sh
./build-appimage.sh --install-deps --install
```

Check: bottom corner shows `omawidget-v2 · v0.2.0`; drag the panel, restart
and confirm the position is restored; turn click-through on, save, close
settings, then reopen settings from the tray icon.

## 한국어

가벼운 바탕화면 위젯 패널입니다 (Rainmeter 대용 핵심만). 테두리 없는
패널이며 이름은 타이틀바에만 나옵니다.

- 위젯은 설정에서 각각 켜고 끌 수 있습니다: 시계/날짜,
  CPU·메모리·디스크·네트워크 속도(1초 갱신, /proc만 읽고 인덱싱 없음),
  달력(이번 달, 오늘 표시, ‹ ›로 달 이동), 메모 한 칸(자동 저장+알림).
- 위쪽 바를 드래그해 옮기면 위치가 저장·복원됩니다.
- 설정(⚙ 버튼, 우클릭, 트레이 아이콘): 위젯 켜기/끄기, 투명도, 크기,
  항상 위에 표시, 클릭 통과, 위치 잠금, 로그인 시 시작, 테마 10종
  (Black, Dark Green, Navy, Dark Gray, Cafe Caramel, Light Gray,
  Slate Blue, Beige Pink, Lavender, Clean White), 영어/한국어,
  위치 초기화, 종료. 저장하면 진행 중/완료/실패 상태가 표시됩니다.
- 클릭 통과를 켜면 위젯을 통과해 클릭됩니다. 빠져나오는 법: 설정을 열면
  패널이 열려 있는 동안 클릭 통과가 자동으로 꺼지고, 트레이 아이콘은
  항상 동작합니다(왼쪽 클릭=설정, 오른쪽 클릭 메뉴=클릭 통과 전환/
  위치 초기화/종료). 갇힐 수 없습니다.
- 잠금을 켜면 드래그로 옮길 수 없고 🔒 표시가 나옵니다.
- 로그인 시 시작은 기본 꺼짐이며, 설정에서 켜고 저장해야 등록됩니다
  (`~/.config/autostart/omawidget.desktop`). 자동 실행은 없습니다.
- 설정 파일: `~/.local/share/omawidget/settings.json`
- 대상: Xubuntu 24.04, KDE, X11.

omawidget-v2 · v0.2.0
