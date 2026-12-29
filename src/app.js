"use strict";
const invoke = window.__TAURI__.core.invoke;
const $ = (id) => document.getElementById(id);

const WIDGET_IDS = ["clock", "weather", "system", "battery", "calendar", "todo", "memo"];
const SHOW_KEY = {
  clock: "show_clock", weather: "show_weather", system: "show_system",
  battery: "show_battery", calendar: "show_calendar", todo: "show_todo", memo: "show_memo",
};
const WEATHER_TTL_MS = 30 * 60 * 1000; // weather cache: 30 minutes

const I18N = {
  en: {
    cpu: "CPU", mem: "Memory", disk: "Disk", net: "Network", battery: "Battery",
    settings: "Settings", widgetsOrder: "Widgets (on/off and order)",
    orderHint: "Use the up/down buttons to change the order shown on the panel.",
    w_clock: "Clock / date", w_weather: "Weather",
    w_system: "CPU / memory / disk / network + graph", w_battery: "Battery",
    w_calendar: "Calendar", w_todo: "To do", w_memo: "Memos",
    weatherCity: "Weather city",
    weatherHint: "Weather comes from Open-Meteo (no key needed) and is cached for 30 minutes. Only the city name you type is sent.",
    weatherLoading: "Loading weather…", weatherFail: "Could not load weather. Showing the last saved value.",
    weatherUpdated: "Updated ", humidity: "Humidity", wind: "Wind",
    noBattery: "No battery (desktop / AC power)",
    charging: "Charging", discharging: "Discharging", full: "Full",
    notCharging: "Not charging", unknown: "Unknown",
    today: "Today", todo: "To do", add: "Add", todoPh: "New to-do…",
    todoLeft: " left", todoAdded: "To-do added.", todoDoneAll: "All done.",
    memoPh: "Memo…", memoTitlePh: "Memo title", memoName: "Memo ",
    memoAdded: "New memo added.", memoDeleted: "Memo deleted.",
    opacity: "Opacity", size: "Size",
    alwaysTop: "Always on top", clickThrough: "Click-through",
    clickThroughHint: "Clicks pass through the widget. To turn it off: tray icon (left-click = settings, right-click menu = toggle click-through). Opening settings always turns click-through off while the panel is open.",
    locked: "Lock position (no dragging)", autostart: "Start on login",
    autostartHint: "Off by default. Registered only when you turn this on and save.",
    theme: "Theme", language: "Language",
    save: "Save", close: "Close", resetPos: "Reset position", quit: "Quit",
    dragTip: "Drag to move · right-click for settings",
    saving: "Saving…", saved: "Saved.", saveFail: "Save failed: ",
    memoSaved: "Memo saved.", resetDone: "Position reset.",
    ctOn: "Click-through is on. Use the tray icon to open settings or turn it off.",
    statsFail: "Could not read system info.",
    up: "Move up", down: "Move down", del: "Delete",
    dow: ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"],
  },
  ko: {
    cpu: "CPU", mem: "메모리", disk: "디스크", net: "네트워크", battery: "배터리",
    settings: "설정", widgetsOrder: "위젯 (켜기/끄기와 순서)",
    orderHint: "위/아래 버튼으로 패널에 보이는 순서를 바꿉니다.",
    w_clock: "시계 / 날짜", w_weather: "날씨",
    w_system: "CPU / 메모리 / 디스크 / 네트워크 + 그래프", w_battery: "배터리",
    w_calendar: "달력", w_todo: "할 일", w_memo: "메모",
    weatherCity: "날씨 도시",
    weatherHint: "날씨는 Open-Meteo에서 가져오며(키 불필요) 30분 동안 캐시됩니다. 입력한 도시 이름만 전송됩니다.",
    weatherLoading: "날씨 불러오는 중…", weatherFail: "날씨를 불러오지 못했습니다. 마지막 저장값을 보여줍니다.",
    weatherUpdated: "갱신 ", humidity: "습도", wind: "바람",
    noBattery: "배터리 없음 (데스크톱 / 전원 연결)",
    charging: "충전 중", discharging: "방전 중", full: "완충",
    notCharging: "충전 안 함", unknown: "알 수 없음",
    today: "오늘", todo: "할 일", add: "추가", todoPh: "새 할 일…",
    todoLeft: "개 남음", todoAdded: "할 일이 추가됐습니다.", todoDoneAll: "전부 완료.",
    memoPh: "메모…", memoTitlePh: "메모 제목", memoName: "메모 ",
    memoAdded: "새 메모가 추가됐습니다.", memoDeleted: "메모가 삭제됐습니다.",
    opacity: "투명도", size: "크기",
    alwaysTop: "항상 위에 표시", clickThrough: "클릭 통과",
    clickThroughHint: "위젯을 통과해 클릭됩니다. 끄는 법: 트레이 아이콘(왼쪽 클릭=설정, 오른쪽 클릭 메뉴=클릭 통과 전환). 설정을 열면 패널이 열려 있는 동안 클릭 통과가 자동으로 꺼집니다.",
    locked: "위치 잠금 (드래그 금지)", autostart: "로그인 시 시작",
    autostartHint: "기본 꺼짐. 켜고 저장해야 등록됩니다.",
    theme: "테마", language: "언어",
    save: "저장", close: "닫기", resetPos: "위치 초기화", quit: "종료",
    dragTip: "드래그로 이동 · 우클릭 설정",
    saving: "저장 중…", saved: "저장됐습니다.", saveFail: "저장 실패: ",
    memoSaved: "메모가 저장됐습니다.", resetDone: "위치가 초기화됐습니다.",
    ctOn: "클릭 통과가 켜져 있습니다. 트레이 아이콘으로 설정을 열거나 끌 수 있습니다.",
    statsFail: "시스템 정보를 읽지 못했습니다.",
    up: "위로 이동", down: "아래로 이동", del: "삭제",
    dow: ["일", "월", "화", "수", "목", "금", "토"],
  },
};

let S = null;            // settings
let calCursor = new Date(); calCursor.setDate(1);
let settingsOpen = false;
let toastTimer = null;
let activeMemo = 0;
let orderDraft = [];     // settings-panel working copy of widget order
let showDraft = {};      // settings-panel working copy of on/off
const cpuHist = [], memHist = []; // graph: last 60 samples (1s each)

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

function normalizeOrder(order) {
  const out = [];
  (order || []).forEach((id) => {
    if (WIDGET_IDS.includes(id) && !out.includes(id)) out.push(id);
  });
  WIDGET_IDS.forEach((id) => { if (!out.includes(id)) out.push(id); });
  return out;
}

function applyI18n() {
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const k = el.getAttribute("data-i18n");
    if (t()[k]) el.textContent = t()[k];
  });
  $("memo").placeholder = t().memoPh;
  $("memoTitle").placeholder = t().memoTitlePh;
  $("todoInput").placeholder = t().todoPh;
  $("dragbar").title = t().dragTip;
  document.documentElement.lang = S.language;
}

function applyVisual() {
  document.documentElement.dataset.theme = S.theme;
  document.documentElement.style.setProperty("--alpha", String(S.opacity));
  document.body.style.zoom = String(S.scale);
  // widget order + on/off
  const main = $("widgets");
  normalizeOrder(S.order).forEach((id) => {
    const el = $("w-" + id);
    if (el) {
      main.appendChild(el);
      el.classList.toggle("hidden", !S[SHOW_KEY[id]]);
    }
  });
  $("lockMark").classList.toggle("hidden", !S.locked);
  $("dragbar").classList.toggle("locked", S.locked);
  applyI18n();
  renderCalendar();
  renderTodos();
  renderMemoTabs();
  renderWeatherFromCache();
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
let saveTimer = null;
function saveSoon(notice) {
  clearTimeout(saveTimer);
  saveTimer = setTimeout(async () => {
    if (await saveAll(false) && notice) toast(notice, 1800);
  }, 700);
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

// ---------- weather (Open-Meteo, no key, 30-minute cache) ----------
function weatherText(code) {
  const ko = S.language === "ko";
  const table = [
    [0, "Clear", "맑음"], [2, "Mostly clear", "대체로 맑음"], [3, "Overcast", "흐림"],
    [48, "Fog", "안개"], [57, "Drizzle", "이슬비"], [67, "Rain", "비"],
    [77, "Snow", "눈"], [82, "Showers", "소나기"], [86, "Snow showers", "눈 소나기"],
    [99, "Thunderstorm", "천둥번개"],
  ];
  for (const [max, en, k] of table) if (code <= max) return ko ? k : en;
  return ko ? "알 수 없음" : "Unknown";
}

function parseWeatherCache() {
  try { return JSON.parse(S.weather_cache || "null"); } catch (_) { return null; }
}

function renderWeather(w) {
  if (!w) {
    $("weatherCity").textContent = S.weather_city || "-";
    $("weatherTemp").textContent = "--°";
    $("weatherText").textContent = "-";
    $("weatherSub").textContent = t().weatherLoading;
    return;
  }
  $("weatherCity").textContent = w.city;
  $("weatherTemp").textContent = Math.round(w.temp) + "°C";
  $("weatherText").textContent = weatherText(w.code);
  const at = new Date(w.at);
  const p = (n) => String(n).padStart(2, "0");
  $("weatherSub").textContent =
    t().humidity + " " + Math.round(w.humidity) + "% · " +
    t().wind + " " + Math.round(w.wind) + " km/h · " +
    Math.round(w.lo) + "° / " + Math.round(w.hi) + "° · " +
    t().weatherUpdated + p(at.getHours()) + ":" + p(at.getMinutes());
}

function renderWeatherFromCache() {
  const w = parseWeatherCache();
  renderWeather(w && w.city === S.weather_city ? w : null);
}

let weatherBusy = false;
async function refreshWeather(force) {
  if (!S.show_weather || weatherBusy) return;
  const cached = parseWeatherCache();
  const fresh = cached && cached.city === S.weather_city &&
    Date.now() - S.weather_cache_at < WEATHER_TTL_MS;
  if (fresh && !force) { renderWeather(cached); return; }
  if (!S.weather_city) { renderWeather(null); return; }
  weatherBusy = true;
  try {
    const geo = await (await fetch(
      "https://geocoding-api.open-meteo.com/v1/search?count=1&name=" +
      encodeURIComponent(S.weather_city))).json();
    const place = geo.results && geo.results[0];
    if (!place) throw new Error("city not found");
    const fc = await (await fetch(
      "https://api.open-meteo.com/v1/forecast?latitude=" + place.latitude +
      "&longitude=" + place.longitude +
      "&current=temperature_2m,relative_humidity_2m,weather_code,wind_speed_10m" +
      "&daily=temperature_2m_max,temperature_2m_min&forecast_days=1&timezone=auto")).json();
    const w = {
      city: S.weather_city,
      temp: fc.current.temperature_2m,
      code: fc.current.weather_code,
      humidity: fc.current.relative_humidity_2m,
      wind: fc.current.wind_speed_10m,
      hi: fc.daily.temperature_2m_max[0],
      lo: fc.daily.temperature_2m_min[0],
      at: Date.now(),
    };
    S.weather_cache = JSON.stringify(w);
    S.weather_cache_at = w.at;
    renderWeather(w);
    saveSoon(null); // persist cache for next start
  } catch (e) {
    if (cached && cached.city === S.weather_city) renderWeather(cached);
    toast(t().weatherFail);
  } finally {
    weatherBusy = false;
  }
}

// ---------- system stats + graph + battery (1s tick) ----------
function fmtRate(bps) {
  if (bps < 1024) return Math.round(bps) + " B/s";
  if (bps < 1024 * 1024) return (bps / 1024).toFixed(1) + " KB/s";
  if (bps < 1024 * 1024 * 1024) return (bps / 1048576).toFixed(1) + " MB/s";
  return (bps / 1073741824).toFixed(2) + " GB/s";
}

function drawGraph() {
  const cv = $("graph");
  const ctx = cv.getContext("2d");
  const W = cv.width, H = cv.height;
  ctx.clearRect(0, 0, W, H);
  const cs = getComputedStyle(document.documentElement);
  const line = (hist, color) => {
    if (hist.length < 2) return;
    ctx.beginPath();
    hist.forEach((v, i) => {
      const x = (i / 59) * (W - 2) + 1;
      const y = H - 3 - (Math.min(100, Math.max(0, v)) / 100) * (H - 6);
      if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
    });
    ctx.strokeStyle = color;
    ctx.lineWidth = 1.6;
    ctx.stroke();
  };
  // faint 50% grid line
  ctx.beginPath();
  ctx.moveTo(0, H / 2); ctx.lineTo(W, H / 2);
  ctx.strokeStyle = cs.getPropertyValue("--border").trim();
  ctx.lineWidth = 1;
  ctx.stroke();
  line(cpuHist, cs.getPropertyValue("--accent").trim());
  line(memHist, cs.getPropertyValue("--muted").trim());
}

let statsWarned = false;
async function tickStats() {
  if ((!S.show_system && !S.show_battery) || settingsOpen) return;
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
    cpuHist.push(st.cpu); if (cpuHist.length > 60) cpuHist.shift();
    memHist.push(st.mem); if (memHist.length > 60) memHist.shift();
    if (S.show_system) drawGraph();
    // battery
    if (st.battery === null || st.battery === undefined) {
      $("barBattery").style.width = "0%";
      $("valBattery").textContent = "-";
      $("batterySub").textContent = t().noBattery;
    } else {
      set("barBattery", "valBattery", st.battery);
      const key = { Charging: "charging", Discharging: "discharging", Full: "full", "Not charging": "notCharging" }[st.battery_status] || "unknown";
      $("batterySub").textContent = t()[key];
    }
    statsWarned = false;
  } catch (e) {
    if (!statsWarned) { toast(t().statsFail); statsWarned = true; }
  }
}

// ---------- to do ----------
function renderTodos() {
  const list = $("todoList");
  list.innerHTML = "";
  (S.todos || []).forEach((todo, i) => {
    const li = document.createElement("li");
    const cb = document.createElement("input");
    cb.type = "checkbox";
    cb.checked = !!todo.done;
    cb.addEventListener("change", () => {
      S.todos[i].done = cb.checked;
      renderTodos();
      saveSoon(null);
    });
    const span = document.createElement("span");
    span.textContent = todo.text;
    if (todo.done) span.className = "done";
    const del = document.createElement("button");
    del.className = "mini";
    del.textContent = "×";
    del.title = t().del;
    del.addEventListener("click", () => {
      S.todos.splice(i, 1);
      renderTodos();
      saveSoon(null);
    });
    li.append(cb, span, del);
    list.appendChild(li);
  });
  const left = (S.todos || []).filter((x) => !x.done).length;
  $("todoCount").textContent = (S.todos || []).length === 0 ? "" :
    left === 0 ? t().todoDoneAll : left + t().todoLeft;
}

function addTodo() {
  const text = $("todoInput").value.trim();
  if (!text) return;
  S.todos = S.todos || [];
  S.todos.push({ text, done: false });
  $("todoInput").value = "";
  renderTodos();
  saveSoon(t().todoAdded);
}

// ---------- memos (multiple) ----------
function renderMemoTabs() {
  S.memos = (S.memos && S.memos.length) ? S.memos : [{ title: "", text: S.memo || "" }];
  if (activeMemo >= S.memos.length) activeMemo = S.memos.length - 1;
  const tabs = $("memoTabs");
  tabs.innerHTML = "";
  S.memos.forEach((memo, i) => {
    const b = document.createElement("button");
    b.className = "tab" + (i === activeMemo ? " active" : "");
    b.textContent = memo.title || (t().memoName + (i + 1));
    b.title = b.textContent;
    b.addEventListener("click", () => {
      syncMemoFromInputs();
      activeMemo = i;
      renderMemoTabs();
    });
    tabs.appendChild(b);
  });
  $("memoTitle").value = S.memos[activeMemo].title || "";
  $("memo").value = S.memos[activeMemo].text || "";
}

function syncMemoFromInputs() {
  if (!S.memos || !S.memos[activeMemo]) return;
  S.memos[activeMemo].title = $("memoTitle").value;
  S.memos[activeMemo].text = $("memo").value;
}

// ---------- settings panel ----------
function renderOrderList() {
  const box = $("orderList");
  box.innerHTML = "";
  orderDraft.forEach((id, i) => {
    const row = document.createElement("div");
    row.className = "order-row";
    const cb = document.createElement("input");
    cb.type = "checkbox";
    cb.checked = !!showDraft[id];
    cb.addEventListener("change", () => { showDraft[id] = cb.checked; });
    const label = document.createElement("span");
    label.textContent = t()["w_" + id] || id;
    const up = document.createElement("button");
    up.className = "mini"; up.textContent = "↑"; up.title = t().up;
    up.disabled = i === 0;
    up.addEventListener("click", () => {
      [orderDraft[i - 1], orderDraft[i]] = [orderDraft[i], orderDraft[i - 1]];
      renderOrderList();
    });
    const down = document.createElement("button");
    down.className = "mini"; down.textContent = "↓"; down.title = t().down;
    down.disabled = i === orderDraft.length - 1;
    down.addEventListener("click", () => {
      [orderDraft[i + 1], orderDraft[i]] = [orderDraft[i], orderDraft[i + 1]];
      renderOrderList();
    });
    row.append(cb, label, up, down);
    box.appendChild(row);
  });
}

function fillSettings() {
  orderDraft = normalizeOrder(S.order);
  showDraft = {};
  WIDGET_IDS.forEach((id) => { showDraft[id] = !!S[SHOW_KEY[id]]; });
  renderOrderList();
  $("sWeatherCity").value = S.weather_city || "";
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
  applyVisual(); // undo unsaved previews (theme/opacity)
  await applyWindow(S.click_through);
  if (S.click_through) toast(t().ctOn, 5000);
}

function readSettingsForm() {
  S.order = normalizeOrder(orderDraft);
  WIDGET_IDS.forEach((id) => { S[SHOW_KEY[id]] = !!showDraft[id]; });
  const city = $("sWeatherCity").value.trim();
  if (city !== S.weather_city) {
    S.weather_city = city;
    S.weather_cache = "";
    S.weather_cache_at = 0;
  }
  S.opacity = Number($("sOpacity").value) / 100;
  S.scale = Number($("sScale").value) / 100;
  S.always_on_top = $("sAlwaysTop").checked;
  S.click_through = $("sClickThrough").checked;
  S.locked = $("sLocked").checked;
  S.autostart = $("sAutostart").checked;
  S.theme = $("sTheme").value;
  S.language = $("sLanguage").value;
  syncMemoFromInputs();
}

// ---------- events ----------
$("gearBtn").addEventListener("click", openSettings);
document.addEventListener("contextmenu", (e) => {
  e.preventDefault();
  if (!settingsOpen && !e.target.closest("textarea, input")) openSettings();
});
$("closeSettingsBtn").addEventListener("click", closeSettings);
$("saveBtn").addEventListener("click", async () => {
  readSettingsForm();
  applyVisual();
  if (await saveAll(true)) {
    await applyWindow(false); // stay clickable until panel closes
    refreshWeather(false);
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
$("calToday").addEventListener("click", () => { calCursor = new Date(); calCursor.setDate(1); renderCalendar(); });
$("weatherRefresh").addEventListener("click", () => refreshWeather(true));
$("todoAdd").addEventListener("click", addTodo);
$("todoInput").addEventListener("keydown", (e) => { if (e.key === "Enter") addTodo(); });
$("memoAdd").addEventListener("click", () => {
  syncMemoFromInputs();
  S.memos.push({ title: "", text: "" });
  activeMemo = S.memos.length - 1;
  renderMemoTabs();
  saveSoon(t().memoAdded);
  $("memoTitle").focus();
});
$("memoDel").addEventListener("click", () => {
  if (S.memos.length <= 1) {
    S.memos = [{ title: "", text: "" }];
    activeMemo = 0;
  } else {
    S.memos.splice(activeMemo, 1);
    if (activeMemo >= S.memos.length) activeMemo = S.memos.length - 1;
  }
  renderMemoTabs();
  saveSoon(t().memoDeleted);
});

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
["memo", "memoTitle"].forEach((id) => {
  $(id).addEventListener("input", () => {
    syncMemoFromInputs();
    saveSoon(t().memoSaved);
  });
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
  S.order = normalizeOrder(S.order);
  S.todos = S.todos || [];
  applyVisual();
  await applyWindow(false);
  if (S.click_through) {
    toast(t().ctOn, 5000);
    setTimeout(() => { if (!settingsOpen) applyWindow(true); }, 1200);
  }
  refreshWeather(false); // cached value shows first; refetch only if stale
  tickStats();
  setInterval(() => { tickClock(); tickStats(); }, 1000);
  setInterval(renderCalendar, 60000);
  setInterval(() => refreshWeather(false), 10 * 60 * 1000); // cache check
})();
