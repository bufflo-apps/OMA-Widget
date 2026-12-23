"use strict";
const invoke = window.__TAURI__.core.invoke;
const $ = (id) => document.getElementById(id);

const I18N = {
  en: {
    cpu: "CPU", mem: "Memory", disk: "Disk", net: "Network",
    settings: "Settings", widgets: "Widgets",
    wClock: "Clock / date", wSystem: "CPU / memory / disk / network",
    wCalendar: "Calendar", wMemo: "Memo",
    opacity: "Opacity", size: "Size",
    alwaysTop: "Always on top", clickThrough: "Click-through",
    clickThroughHint: "Clicks pass through the widget. To turn it off: tray icon (left-click = settings, right-click menu = toggle click-through). Opening settings always turns click-through off while the panel is open.",
    locked: "Lock position (no dragging)", autostart: "Start on login",
    autostartHint: "Off by default. Registered only when you turn this on and save.",
    theme: "Theme", language: "Language",
    save: "Save", close: "Close", resetPos: "Reset position", quit: "Quit",
    memoPh: "Memo…", dragTip: "Drag to move · right-click for settings",
    saving: "Saving…", saved: "Saved.", saveFail: "Save failed: ",
    memoSaved: "Memo saved.", resetDone: "Position reset.",
    ctOn: "Click-through is on. Use the tray icon to open settings or turn it off.",
    statsFail: "Could not read system info.",
    dow: ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"],
  },
  ko: {
    cpu: "CPU", mem: "메모리", disk: "디스크", net: "네트워크",
    settings: "설정", widgets: "위젯",
    wClock: "시계 / 날짜", wSystem: "CPU / 메모리 / 디스크 / 네트워크",
    wCalendar: "달력", wMemo: "메모",
    opacity: "투명도", size: "크기",
    alwaysTop: "항상 위에 표시", clickThrough: "클릭 통과",
    clickThroughHint: "위젯을 통과해 클릭됩니다. 끄는 법: 트레이 아이콘(왼쪽 클릭=설정, 오른쪽 클릭 메뉴=클릭 통과 전환). 설정을 열면 패널이 열려 있는 동안 클릭 통과가 자동으로 꺼집니다.",
    locked: "위치 잠금 (드래그 금지)", autostart: "로그인 시 시작",
    autostartHint: "기본 꺼짐. 켜고 저장해야 등록됩니다.",
    theme: "테마", language: "언어",
    save: "저장", close: "닫기", resetPos: "위치 초기화", quit: "종료",
    memoPh: "메모…", dragTip: "드래그로 이동 · 우클릭 설정",
    saving: "저장 중…", saved: "저장됐습니다.", saveFail: "저장 실패: ",
    memoSaved: "메모가 저장됐습니다.", resetDone: "위치가 초기화됐습니다.",
    ctOn: "클릭 통과가 켜져 있습니다. 트레이 아이콘으로 설정을 열거나 끌 수 있습니다.",
    statsFail: "시스템 정보를 읽지 못했습니다.",
    dow: ["일", "월", "화", "수", "목", "금", "토"],
  },
};

let S = null;            // settings
let calCursor = new Date(); calCursor.setDate(1);
let settingsOpen = false;
let toastTimer = null;

const t = () => I18N[S.language] || I18N.en;

function toast(msg, ms) {
  const el = $("toast");
  el.textContent = msg;
  el.classList.remove("hidden");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => el.classList.add("hidden"), ms || 3500);
}
function status(kind, msg) {
  const el = $("status");
  el.className = kind;
  el.textContent = msg;
  el.classList.remove("hidden");
}

function applyI18n() {
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const k = el.getAttribute("data-i18n");
    if (t()[k]) el.textContent = t()[k];
  });
  $("memo").placeholder = t().memoPh;
  $("dragbar").title = t().dragTip;
  document.documentElement.lang = S.language;
}

function applyVisual() {
  document.documentElement.dataset.theme = S.theme;
  document.documentElement.style.setProperty("--alpha", String(S.opacity));
  document.body.style.zoom = String(S.scale);
  $("w-clock").classList.toggle("hidden", !S.show_clock);
  $("w-system").classList.toggle("hidden", !S.show_system);
  $("w-calendar").classList.toggle("hidden", !S.show_calendar);
  $("w-memo").classList.toggle("hidden", !S.show_memo);
  $("lockMark").classList.toggle("hidden", !S.locked);
  $("dragbar").classList.toggle("locked", S.locked);
  applyI18n();
  renderCalendar();
  tickClock();
}

async function applyWindow(clickThrough) {
  try {
    await invoke("apply_window", {
      alwaysOnTop: S.always_on_top,
      clickThrough: !!clickThrough,
      scale: S.scale,
    });
  } catch (e) { toast(String(e)); }
}

// ---------- clock / calendar ----------
function tickClock() {
  const now = new Date();
  const p = (n) => String(n).padStart(2, "0");
  $("clockTime").textContent = p(now.getHours()) + ":" + p(now.getMinutes()) + ":" + p(now.getSeconds());
  $("clockDate").textContent = now.toLocaleDateString(
    S.language === "ko" ? "ko-KR" : "en-US",
    { year: "numeric", month: "long", day: "numeric", weekday: "long" });
}

function renderCalendar() {
  const y = calCursor.getFullYear(), m = calCursor.getMonth();
  $("calTitle").textContent = calCursor.toLocaleDateString(
    S.language === "ko" ? "ko-KR" : "en-US", { year: "numeric", month: "long" });
  const first = new Date(y, m, 1).getDay();
  const days = new Date(y, m + 1, 0).getDate();
  const today = new Date();
  let html = t().dow.map((d) => '<div class="dow">' + d + "</div>").join("");
  for (let i = 0; i < first; i++) html += "<div></div>";
  for (let d = 1; d <= days; d++) {
    const dow = new Date(y, m, d).getDay();
    const isToday = y === today.getFullYear() && m === today.getMonth() && d === today.getDate();
    html += '<div class="day' + (isToday ? " today" : "") + (dow === 0 ? " sun" : "") + '">' + d + "</div>";
  }
  $("calGrid").innerHTML = html;
}

// ---------- system stats (1s) ----------
function fmtRate(bps) {
  if (bps < 1024) return Math.round(bps) + " B/s";
  if (bps < 1024 * 1024) return (bps / 1024).toFixed(1) + " KB/s";
  if (bps < 1024 * 1024 * 1024) return (bps / 1048576).toFixed(1) + " MB/s";
  return (bps / 1073741824).toFixed(2) + " GB/s";
}
let statsWarned = false;
async function tickStats() {
  if (!S.show_system || settingsOpen) return;
  try {
    const st = await invoke("get_stats");
    const set = (bar, val, v) => {
      $(bar).style.width = v.toFixed(0) + "%";
      $(val).textContent = v.toFixed(0) + "%";
    };
    set("barCpu", "valCpu", st.cpu);
    set("barMem", "valMem", st.mem);
    set("barDisk", "valDisk", st.disk);
    $("valNet").textContent = "↓ " + fmtRate(st.down_bps) + "  ↑ " + fmtRate(st.up_bps);
    statsWarned = false;
  } catch (e) {
    if (!statsWarned) { toast(t().statsFail); statsWarned = true; }
  }
}

// ---------- settings panel ----------
function fillSettings() {
  $("sShowClock").checked = S.show_clock;
  $("sShowSystem").checked = S.show_system;
  $("sShowCalendar").checked = S.show_calendar;
  $("sShowMemo").checked = S.show_memo;
  $("sOpacity").value = Math.round(S.opacity * 100);
  $("opacityVal").textContent = Math.round(S.opacity * 100) + "%";
  $("sScale").value = Math.round(S.scale * 100);
  $("scaleVal").textContent = Math.round(S.scale * 100) + "%";
  $("sAlwaysTop").checked = S.always_on_top;
  $("sClickThrough").checked = S.click_through;
  $("sLocked").checked = S.locked;
  $("sAutostart").checked = S.autostart;
  $("sTheme").value = S.theme;
  $("sLanguage").value = S.language;
}

async function openSettings() {
  settingsOpen = true;
  fillSettings();
  $("widgets").classList.add("hidden");
  $("settings").classList.remove("hidden");
  $("status").classList.add("hidden");
  await applyWindow(false); // panel always clickable while open
}

async function closeSettings() {
  settingsOpen = false;
  $("settings").classList.add("hidden");
  $("widgets").classList.remove("hidden");
  await applyWindow(S.click_through);
  if (S.click_through) toast(t().ctOn, 5000);
}

function readSettingsForm() {
  S.show_clock = $("sShowClock").checked;
  S.show_system = $("sShowSystem").checked;
  S.show_calendar = $("sShowCalendar").checked;
  S.show_memo = $("sShowMemo").checked;
  S.opacity = Number($("sOpacity").value) / 100;
  S.scale = Number($("sScale").value) / 100;
  S.always_on_top = $("sAlwaysTop").checked;
  S.click_through = $("sClickThrough").checked;
  S.locked = $("sLocked").checked;
  S.autostart = $("sAutostart").checked;
  S.theme = $("sTheme").value;
  S.language = $("sLanguage").value;
  S.memo = $("memo").value;
}

async function saveAll(showStatus) {
  if (showStatus) status("working", t().saving);
  try {
    await invoke("save_settings", { settings: S });
    if (showStatus) status("done", t().saved);
    return true;
  } catch (e) {
    if (showStatus) status("error", t().saveFail + e);
    else toast(t().saveFail + e);
    return false;
  }
}

// ---------- events ----------
$("gearBtn").addEventListener("click", openSettings);
document.addEventListener("contextmenu", (e) => {
  e.preventDefault();
  if (!settingsOpen) openSettings();
});
$("closeSettingsBtn").addEventListener("click", closeSettings);
$("saveBtn").addEventListener("click", async () => {
  readSettingsForm();
  applyVisual();
  if (await saveAll(true)) {
    await applyWindow(false); // stay clickable until panel closes
  }
});
$("resetPosBtn").addEventListener("click", async () => {
  try { await invoke("reset_position"); status("done", t().resetDone); }
  catch (e) { status("error", String(e)); }
});
$("quitBtn").addEventListener("click", () => invoke("quit_app"));
$("sOpacity").addEventListener("input", () => {
  $("opacityVal").textContent = $("sOpacity").value + "%";
  document.documentElement.style.setProperty("--alpha", String(Number($("sOpacity").value) / 100));
});
$("sScale").addEventListener("input", () => {
  $("scaleVal").textContent = $("sScale").value + "%";
});
$("sTheme").addEventListener("change", () => {
  document.documentElement.dataset.theme = $("sTheme").value;
});
$("calPrev").addEventListener("click", () => { calCursor.setMonth(calCursor.getMonth() - 1); renderCalendar(); });
$("calNext").addEventListener("click", () => { calCursor.setMonth(calCursor.getMonth() + 1); renderCalendar(); });

// drag to move (unless locked); position saved on move, debounced
$("dragbar").addEventListener("mousedown", async (e) => {
  if (S.locked || e.target.id === "gearBtn") return;
  try { await window.__TAURI__.window.getCurrentWindow().startDragging(); } catch (_) {}
});
let moveTimer = null;
window.__TAURI__.window.getCurrentWindow().onMoved(({ payload }) => {
  clearTimeout(moveTimer);
  moveTimer = setTimeout(() => {
    invoke("save_position", { x: payload.x, y: payload.y }).catch(() => {});
  }, 400);
});

// memo auto-save (debounced) with completion notice
let memoTimer = null;
$("memo").addEventListener("input", () => {
  clearTimeout(memoTimer);
  memoTimer = setTimeout(async () => {
    S.memo = $("memo").value;
    if (await saveAll(false)) toast(t().memoSaved, 1800);
  }, 800);
});

// tray escapes: settings / click-through toggled from tray
window.__TAURI__.event.listen("open-settings", () => { if (!settingsOpen) openSettings(); });
window.__TAURI__.event.listen("settings-changed", async () => {
  S = await invoke("load_settings");
  applyVisual();
  if (!settingsOpen && S.click_through) toast(t().ctOn, 5000);
});

// ---------- init ----------
(async () => {
  S = await invoke("load_settings");
  $("memo").value = S.memo || "";
  applyVisual();
  await applyWindow(false);
  if (S.click_through) {
    toast(t().ctOn, 5000);
    setTimeout(() => { if (!settingsOpen) applyWindow(true); }, 1200);
  }
  tickStats();
  setInterval(() => { tickClock(); tickStats(); }, 1000);
  setInterval(renderCalendar, 60000);
})();
