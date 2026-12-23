const $ = (sel) => document.querySelector(sel);
const $$ = (sel) => document.querySelectorAll(sel);

const grid = $("#grid");
const searchInput = $("#search");
const emptyEl = $("#empty");
const emptyTitle = $("#empty-title");
const emptyText = $("#empty-text");
const toastEl = $("#toast");
const statusEl = $("#status");
const settingsEl = $("#settings");
const settingsBtn = $("#settings-btn");
const settingsClose = $("#settings-close");

const state = {
  clips: [],
  counts: {},
  selected: 0,
  filter: "text",
  range: "all",
  query: "",
  animate: true,
};

/* ───────── جسر Tauri ───────── */
function invoke(cmd, args) {
  const fn = window.__TAURI__?.core?.invoke ?? window.__TAURI__?.invoke;
  if (!fn) return Promise.reject(new Error("Tauri bridge unavailable"));
  return fn(cmd, args);
}

/* ───────── اللغات ───────── */
const I18N = {
  ar: {
    dir: "rtl",
    title: "لقطة",
    tagline: "حافظتك بلا نهاية",
    search: "ابحث في كل ما نسخته...",
    filters: { all: "الكل", text: "نصوص", link: "روابط", code: "أكواد", image: "صور", pinned: "مثبتة ★" },
    types: { text: "نص", link: "رابط", code: "كود", image: "صورة" },
    sections: { text: "النصوص", images: "الصور" },
    emptyTitle: "لا شيء هنا بعد",
    emptyText: "انسخ أي نص وسيظهر هنا فورًا",
    emptySearchTitle: "لا نتائج",
    emptySearchText: "جرّب كلمة أخرى أو غيّر التصنيف",
    emptyFilterTitle: "لا يوجد شيء من هذا النوع بعد",
    emptyFilterText: "انسخ عنصرًا وسيظهر هنا فورًا",
    emptyPinnedTitle: "لا عناصر مثبتة",
    emptyPinnedText: "اضغط Ctrl+P على أي بطاقة لتثبيتها هنا",
    searchBy: {
      all: "ابحث في كل ما نسخته...",
      text: "ابحث في النصوص...",
      link: "ابحث في الروابط...",
      code: "ابحث في الأكواد...",
      image: "ابحث في الصور...",
      pinned: "ابحث في المثبتة...",
    },
    hints: { nav: "تنقل", paste: "لصق", pin: "تثبيت", del: "حذف", quit: "خروج", view: "عرض" },
    copy: "نسخ",
    view: "عرض الكل",
    pin: "تثبيت",
    viewerCopy: "نسخ النص",
    status: "جاهزة",
    deleted: "حُذفت",
    toast: "نُسخت إلى الحافظة ✓",
    copyFailed: "تعذّر النسخ",
    disconnected: "تعذّر الاتصال بالتطبيق",
    previewMode: "وضع المعاينة — افتح تطبيق لقطة المثبّت للحافظة الحقيقية",
    chars: "حرف",
    settings: "الإعدادات",
    language: "اللغة",
    close: "إغلاق",
    minimize: "تصغير",
    credit: "صنع بواسطة khalid7rbsa",
    appearance: "المظهر",
    themeDark: "داكن",
    themeLight: "فاتح",
    themeAuto: "تلقائي",
    themeSunset: "غروب",
    retention: "عدد العناصر المحفوظة",
    opacity: "شفافية الواجهة",
    behavior: "السلوك",
    clickCopy: "النسخ عند النقر",
    clickCopySub: "نسخ البطاقة فور الضغط عليها",
    ignoreSecrets: "تجاهل كلمات السر",
    ignoreSecretsSub: "لا تحفظ النصوص التي تشبه كلمات السر",
    autostart: "التشغيل مع ويندوز",
    autostartSub: "يعمل التطبيق تلقائيًا عند تشغيل الجهاز",
    clearHistory: "مسح كل السجل",
    confirmClear: "متأكد؟ اضغط مرة أخرى",
    items: "عنصر",
    ranges: { all: "كل الوقت", today: "اليوم", week: "7 أيام", month: "30 يومًا" },
    shortcut: "الاختصار",
    hotkeyHint: "اضغط لتغيير الاختصار",
    pressKeys: "اضغط الاختصار الجديد...",
    hotkeySaved: "حُفظ الاختصار",
    hotkeyFailed: "هذا الاختصار مستخدم من تطبيق آخر",
    security: "الأمان",
    password: "كلمة مرور السجل",
    passwordOn: "مفعّلة",
    passwordOff: "غير مفعّلة",
    enable: "تفعيل",
    remove: "إزالة",
    save: "حفظ",
    lock: "قفل",
    lockNow: "قفل الآن",
    lockNowSub: "إخفاء السجل حتى تُدخل كلمة المرور",
    newPassword: "كلمة مرور جديدة",
    currentPassword: "كلمة المرور الحالية",
    passwordPlaceholder: "كلمة المرور",
    lockedTitle: "السجل مقفل",
    lockedText: "أدخل كلمة المرور للوصول إلى نسخك",
    unlock: "فتح",
    wrongPassword: "كلمة المرور غير صحيحة",
    backup: "نسخة احتياطية",
    export: "تصدير",
    import: "استيراد",
    exported: "تم التصدير إلى سطح المكتب",
    imported: "عنصر أُضيف",
    failed: "تعذّر إتمام العملية",
    saved: "تم الحفظ",
    sync: "المزامنة عبر Google Drive",
    syncAuto: "مزامنة تلقائية",
    syncAutoSub: "دمج السجل مع ملف داخل مجلد Drive عند التشغيل",
    syncNow: "مزامنة الآن",
    synced: "عنصر تمت مزامنته",
    syncFailed: "تعذّرت المزامنة — تأكد من مجلد Drive",
    pasteOnEnter: "اللصق المباشر",
    pasteOnEnterSub: "عند Enter يُلصق النص في البرنامج السابق",
    quickPaste: "لصق فوري",
    quickPasteSub: "يلصق آخر عنصر مباشرة في المكان الذي تكتب فيه دون فتح النافذة",
    quickHotkeyHint: "لصق فوري لآخر عنصر",
    shortcutHint: "Ctrl+Shift+V يفتح السجل للاختيار · Ctrl+Shift+B يلصق آخر عنصر فورًا في مكان الكتابة.",
    transformFailed: "تعذّر التحويل",
    jsonTransform: "تنسيق JSON",
    tabGeneral: "عام",
    tabSync: "Drive والنسخ",
    tabSecurity: "الأمان",
    connectDrive: "الاتصال بـ Google Drive",
    driveConnected: "متصل:",
    driveNotConnected: "غير متصل — اضغط أيقونة Google للاتصال",
    driveNotFound: "لم أجد Google Drive على جهازك — فتحت صفحة التنزيل",
    driveConnectedToast: "تم ربط مجلد Google Drive",
    driveAccount: "حساب Google Drive",
    driveHint: "سجّل الدخول إلى Google Drive لسطح المكتب، ثم اضغط الأيقونة — سيُرسل التطبيق نسخك إلى مجلد Drive تلقائيًا.",
    time: {
      now: "الآن",
      min: (m) => `قبل ${m} دقيقة`,
      hour: (h) => `قبل ${h} ساعة`,
      yesterday: "أمس",
      day: (d) => `قبل ${d} يوم`,
      month: (mo) => `قبل ${mo} شهر`,
      year: (y) => `قبل ${y} سنة`,
    },
  },
  en: {
    dir: "ltr",
    title: "Loqta",
    tagline: "Your endless clipboard",
    search: "Search everything you copied...",
    filters: { all: "All", text: "Text", link: "Links", code: "Code", image: "Images", pinned: "Pinned ★" },
    types: { text: "Text", link: "Link", code: "Code", image: "Image" },
    sections: { text: "Text", images: "Images" },
    emptyTitle: "Nothing here yet",
    emptyText: "Copy any text and it will appear here",
    emptySearchTitle: "No results",
    emptySearchText: "Try another word or change the filter",
    emptyFilterTitle: "Nothing of this type yet",
    emptyFilterText: "Copy something and it will appear here",
    emptyPinnedTitle: "No pinned items",
    emptyPinnedText: "Press Ctrl+P on any card to pin it here",
    searchBy: {
      all: "Search everything you copied...",
      text: "Search text...",
      link: "Search links...",
      code: "Search code...",
      image: "Search images...",
      pinned: "Search pinned...",
    },
    hints: { nav: "Navigate", paste: "Paste", pin: "Pin", del: "Delete", quit: "Quit", view: "View" },
    copy: "Copy",
    view: "View all",
    pin: "Pin",
    viewerCopy: "Copy text",
    status: "Ready",
    deleted: "Deleted",
    toast: "Copied to clipboard ✓",
    copyFailed: "Copy failed",
    disconnected: "Can't reach the app",
    previewMode: "Preview mode — open the installed Loqta app for the real clipboard",
    chars: "chars",
    settings: "Settings",
    language: "Language",
    close: "Close",
    minimize: "Minimize",
    credit: "Made by khalid7rbsa",
    appearance: "Appearance",
    themeDark: "Dark",
    themeLight: "Light",
    themeAuto: "Auto",
    themeSunset: "Sunset",
    retention: "Items kept",
    opacity: "Interface opacity",
    behavior: "Behavior",
    clickCopy: "Copy on click",
    clickCopySub: "Copy a card as soon as you click it",
    ignoreSecrets: "Ignore secrets",
    ignoreSecretsSub: "Skip text that looks like a password",
    autostart: "Start with Windows",
    autostartSub: "Launch automatically when the device starts",
    clearHistory: "Clear all history",
    confirmClear: "Sure? Click again",
    items: "items",
    ranges: { all: "All time", today: "Today", week: "7 days", month: "30 days" },
    shortcut: "Shortcut",
    hotkeyHint: "Click to change the shortcut",
    pressKeys: "Press the new shortcut...",
    hotkeySaved: "Shortcut saved",
    hotkeyFailed: "This shortcut is used by another app",
    security: "Security",
    password: "History password",
    passwordOn: "Enabled",
    passwordOff: "Disabled",
    enable: "Enable",
    remove: "Remove",
    save: "Save",
    lock: "Lock",
    lockNow: "Lock now",
    lockNowSub: "Hide history until you enter the password",
    newPassword: "New password",
    currentPassword: "Current password",
    passwordPlaceholder: "Password",
    lockedTitle: "History locked",
    lockedText: "Enter the password to access your clips",
    unlock: "Unlock",
    wrongPassword: "Wrong password",
    backup: "Backup",
    export: "Export",
    import: "Import",
    exported: "Exported to the desktop",
    imported: "items added",
    failed: "Operation failed",
    saved: "Saved",
    sync: "Sync via Google Drive",
    syncAuto: "Automatic sync",
    syncAutoSub: "Merge history with a file in your Drive folder on startup",
    syncNow: "Sync now",
    synced: "items synced",
    syncFailed: "Sync failed — check your Drive folder",
    pasteOnEnter: "Direct paste",
    pasteOnEnterSub: "Enter pastes the text into the previous app",
    quickPaste: "Instant paste",
    quickPasteSub: "Pastes the latest item right where you type, without opening the window",
    quickHotkeyHint: "Instant paste of the latest item",
    shortcutHint: "Ctrl+Shift+V opens the history to pick · Ctrl+Shift+B pastes the latest item instantly where you type.",
    transformFailed: "Transform failed",
    jsonTransform: "Format JSON",
    tabGeneral: "General",
    tabSync: "Drive & backup",
    tabSecurity: "Security",
    connectDrive: "Connect Google Drive",
    driveConnected: "Connected:",
    driveNotConnected: "Not connected — click the Google icon",
    driveNotFound: "Google Drive not found — opened the download page",
    driveConnectedToast: "Google Drive folder linked",
    driveAccount: "Google Drive account",
    driveHint: "Sign in to Google Drive for desktop, then click the icon — your clips are sent to your Drive folder automatically.",
    time: {
      now: "now",
      min: (m) => `${m}m ago`,
      hour: (h) => `${h}h ago`,
      yesterday: "yesterday",
      day: (d) => `${d}d ago`,
      month: (mo) => `${mo}mo ago`,
      year: (y) => `${y}y ago`,
    },
  },
};

let lang = localStorage.getItem("loqta.lang") || "ar";
let t = I18N[lang] || I18N.ar;

function applyLang(next) {
  lang = I18N[next] ? next : "ar";
  t = I18N[lang];
  localStorage.setItem("loqta.lang", lang);

  document.documentElement.lang = lang;
  document.documentElement.dir = t.dir;
  document.title = t.title;

  $$("[data-i18n]").forEach((el) => {
    const val = el.dataset.i18n.split(".").reduce((o, k) => o?.[k], t);
    if (typeof val === "string") el.textContent = val;
  });

  searchInput.placeholder = t.search;
  updatePlaceholder();
  $$("[data-i18n-placeholder]").forEach((el) => {
    const val = el.dataset.i18nPlaceholder.split(".").reduce((o, k) => o?.[k], t);
    if (typeof val === "string") el.placeholder = val;
  });
  settingsBtn.title = t.settings;
  settingsClose.title = t.close;
  const winMin = $("#win-min");
  const winClose = $("#win-close");
  if (winMin) winMin.title = t.minimize;
  if (winClose) winClose.title = t.close;
  const viewerCopyBtn = $("#viewer-copy");
  const viewerCloseBtn = $("#viewer-close");
  if (viewerCopyBtn) viewerCopyBtn.title = t.copy;
  if (viewerCloseBtn) viewerCloseBtn.title = t.close;
  toastEl.textContent = t.toast;

  if (viewerClip) {
    $("#viewer-type").textContent = t.types[viewerClip.kind] || t.types.text;
    $("#viewer-time").textContent = relTime(viewerClip.created);
    $("#viewer-len").textContent =
      viewerClip.kind === "image" ? "" : `${viewerClip.len ?? 0} ${t.chars}`;
  }

  $$(".lang-btn").forEach((b) => b.classList.toggle("active", b.dataset.lang === lang));

  const clearBtn = $("#clear-btn");
  if (clearBtn) {
    clearTimeout(confirmTimer);
    clearBtn.classList.remove("danger-armed");
  }

  state.animate = true;
  render();
}

/* ───────── أيقونات ───────── */
const ICONS = {
  text: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8z"/><path d="M14 3v5h5"/><path d="M9 13h6M9 17h4"/></svg>`,
  link: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M10 13.5a4 4 0 0 0 5.66 0l2.83-2.83a4 4 0 0 0-5.66-5.66l-1.41 1.41"/><path d="M14 10.5a4 4 0 0 0-5.66 0L5.5 13.33a4 4 0 0 0 5.66 5.66l1.41-1.41"/></svg>`,
  code: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="m9 8-4 4 4 4"/><path d="m15 8 4 4-4 4"/></svg>`,
  image: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="3"/><circle cx="8.5" cy="8.5" r="1.5"/><path d="m21 15-5-5L5 21"/></svg>`,
};

const PIN_ICON = `<svg viewBox="0 0 24 24" fill="currentColor" stroke="currentColor" stroke-width="1" stroke-linejoin="round"><path d="m12 3 2.7 5.6 6.1.9-4.4 4.3 1 6.1-5.4-2.9-5.4 2.9 1-6.1L3.2 9.5l6.1-.9z"/></svg>`;

const COPY_ICON = `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="9" y="9" width="12" height="12" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/></svg>`;

const EXPAND_ICON = `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M8 3H5a2 2 0 0 0-2 2v3M16 3h3a2 2 0 0 1 2 2v3M8 21H5a2 2 0 0 1-2-2v-3M16 21h3a2 2 0 0 0 2-2v-3"/></svg>`;

/* ───────── أدوات ───────── */
function esc(s) {
  return String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
}

function updatePlaceholder() {
  searchInput.placeholder = (t.searchBy && t.searchBy[state.filter]) || t.search;
}

function updateCounts(map) {
  state.counts = map || {};
  $$(".chip").forEach((chip) => {
    const badge = chip.querySelector(".chip-count");
    if (badge) badge.textContent = state.counts[chip.dataset.filter] ?? 0;
  });
}

function relTime(ms) {
  if (ms == null || !Number.isFinite(Number(ms))) return "";
  const diff = Math.max(0, Date.now() - ms) / 1000;
  if (diff < 45) return t.time.now;
  const m = Math.floor(diff / 60);
  if (m < 60) return t.time.min(m);
  const h = Math.floor(m / 60);
  if (h < 24) return t.time.hour(h);
  const d = Math.floor(h / 24);
  if (d === 1) return t.time.yesterday;
  if (d < 30) return t.time.day(d);
  const mo = Math.floor(d / 30);
  if (mo < 12) return t.time.month(mo);
  return t.time.year(Math.floor(mo / 12));
}

/* ───────── العرض ───────── */
function render() {
  const clips = state.clips;
  emptyEl.classList.toggle("hidden", clips.length > 0);

  const searching = state.query.trim() !== "";
  if (searching) {
    emptyTitle.textContent = t.emptySearchTitle;
    emptyText.textContent = t.emptySearchText;
  } else if (state.filter === "pinned") {
    emptyTitle.textContent = t.emptyPinnedTitle;
    emptyText.textContent = t.emptyPinnedText;
  } else if (state.filter !== "all") {
    emptyTitle.textContent = t.emptyFilterTitle;
    emptyText.textContent = t.emptyFilterText;
  } else {
    emptyTitle.textContent = t.emptyTitle;
    emptyText.textContent = t.emptyText;
  }

  const counts = {
    text: clips.filter((c) => c.kind !== "image").length,
    image: clips.filter((c) => c.kind === "image").length,
  };

  let html = "";
  let lastGroup = null;

  clips.forEach((clip, i) => {
    const group = clip.kind === "image" ? "image" : "text";
    if (state.filter === "all" && group !== lastGroup) {
      lastGroup = group;
      const label = group === "image" ? t.sections.images : t.sections.text;
      html += `<div class="section-head"><span class="section-title">${label}</span><span class="section-count">${counts[group]}</span></div>`;
    }
      const delay = Math.min(i, 12) * 18;
      const anim = state.animate ? "anim" : "";
      const isImage = clip.kind === "image";
      html += `
      <article class="card ${anim} ${i === state.selected ? "selected" : ""}" data-index="${i}" data-kind="${clip.kind}" style="animation-delay:${delay}ms">
        <div class="card-head">
          <span class="type-chip">${ICONS[clip.kind] || ICONS.text}</span>
          <span class="type-name">${t.types[clip.kind] || t.types.text}</span>
          <div class="card-actions">
            <button class="mini" data-copy="${clip.id}" title="${t.copy}">${COPY_ICON}</button>
            <button class="mini" data-open="${clip.id}" title="${t.view}">${EXPAND_ICON}</button>
            <button class="mini ${clip.pinned ? "on" : ""}" data-pin="${clip.id}" title="${t.pin}">${PIN_ICON}</button>
          </div>
        </div>
        ${
          isImage
            ? `<div class="thumb"><img src="${esc(clip.content)}" alt=""></div>`
            : `<div class="content" dir="${clip.kind === "code" ? "ltr" : "auto"}">${esc(clip.content)}</div>`
        }
        <div class="meta">
          <span>${relTime(clip.created)}</span>
          ${isImage ? "" : `<span class="chars">${clip.len ?? 0} ${t.chars}</span>`}
        </div>
      </article>`;
  });

  grid.innerHTML = html;

  state.animate = false;

  const selectedEl = grid.querySelector(".card.selected");
  if (selectedEl) selectedEl.scrollIntoView({ block: "nearest" });
}

/* ───────── التحميل ───────── */
let loadSeq = 0;

async function load({ resetSelection = false } = {}) {
  const seq = ++loadSeq;
  try {
    const clips = await invoke("list_clips", { query: state.query, filter: state.filter, range: state.range });
    if (seq !== loadSeq) return;

    // النصوص في قسم والصور في قسم
    if (state.filter === "all") {
      const texts = clips.filter((c) => c.kind !== "image");
      const images = clips.filter((c) => c.kind === "image");
      clips.splice(0, clips.length, ...texts, ...images);
    }

    invoke("counts")
      .then((m) => {
        if (seq === loadSeq) updateCounts(m);
      })
      .catch(() => {}); // تجاهل نتيجة قديمة وصلت متأخرة
    const prev = state.clips;
    const prevId = resetSelection ? null : prev[state.selected]?.id;

    const same =
      clips.length === prev.length &&
      clips.every(
        (c, i) =>
          c.id === prev[i].id &&
          c.pinned === prev[i].pinned &&
          c.created === prev[i].created &&
          c.len === prev[i].len &&
          c.content === prev[i].content,
      );

    state.clips = clips;

    if (prevId != null) {
      const idx = clips.findIndex((c) => c.id === prevId);
      state.selected = idx >= 0 ? idx : Math.min(state.selected, Math.max(0, clips.length - 1));
    } else {
      state.selected = 0;
    }

    if (same && !resetSelection) return;

    state.animate = true;
    render();
    statusEl.textContent = t.status;
  } catch (err) {
    if (seq !== loadSeq) return;
    if (window.__TAURI__) {
      console.error(err);
      statusEl.textContent = t.disconnected;
    } else {
      statusEl.textContent = t.previewMode;
    }
  }
}

/* ───────── أوامر ───────── */
async function hideWindow() {
  try {
    await invoke("hide_window");
  } catch (err) {
    console.error(err);
  }
}

async function copyById(id, { paste = false } = {}) {
  try {
    await invoke("copy_clip", { id });
    showToast();
    if (paste) {
      await invoke("paste_now");
    } else {
      setTimeout(hideWindow, 170);
    }
  } catch (err) {
    console.error(err);
    statusEl.textContent = t.copyFailed;
  }
}

async function copySelected() {
  const clip = state.clips[state.selected];
  if (!clip) return;
  await copyById(clip.id, { paste: settings.paste_on_enter });
}

async function togglePin(id) {
  const clip = state.clips.find((c) => c.id === id);
  if (!clip) return;
  try {
    await invoke("set_pinned", { id, pinned: !clip.pinned });
    await load();
  } catch (err) {
    console.error(err);
  }
}

async function deleteSelected() {
  const clip = state.clips[state.selected];
  if (!clip) return;
  try {
    await invoke("delete_clip", { id: clip.id });
    state.animate = true;
    await load();
    statusEl.textContent = t.deleted;
  } catch (err) {
    console.error(err);
  }
}

/* ───────── توست ───────── */
let toastTimer;
function showToast(message) {
  toastEl.textContent = message || t.toast;
  toastEl.classList.add("show");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => toastEl.classList.remove("show"), 1400);
}

/* ───────── الإعدادات ───────── */
function openSettings() {
  settingsEl.classList.remove("hidden");
  searchInput.blur();
  updateStats();
}

function closeSettings() {
  settingsEl.classList.add("hidden");
  searchInput.focus();
}

/* ───────── الإعدادات الاحترافية ───────── */
const settings = {
  max_items: 2000,
  ignore_secrets: true,
  click_copy: true,
  autostart: false,
  opacity: 96,
  theme: "dark",
  paste_on_enter: false,
  hotkey: "ctrl+shift+v",
  quick_hotkey: "ctrl+shift+b",
  sync_enabled: false,
  sync_folder: "",
};

/* الحد الأدنى الآمن لكل مظهر حتى لا تفقد الواجهة وضوحها */
const OPACITY_FLOOR = { dark: 55, light: 65, sunset: 55 };

/* 10..100 على المقياس تُوزّع بذكاء على floor..100 حسب ألوان المظهر */
function effectiveAlpha(value) {
  const raw = Math.min(100, Math.max(10, Number(value) || 96));
  const floor = OPACITY_FLOOR[document.documentElement.dataset.theme] ?? 55;
  // لا ينزل أبدًا تحت الحد المقروء للمظهر، وفوقه يتبع القيمة بدقة
  return Math.max(floor, raw);
}

function applyOpacity(value) {
  const raw = Math.min(100, Math.max(10, Number(value) || 96));
  const alpha = effectiveAlpha(raw);
  document.documentElement.style.setProperty("--panel-alpha", String(alpha / 100));
  const label = $("#opacity-value");
  if (label) label.textContent = `${alpha}%`;
  const slider = $("#opacity");
  if (slider && Number(slider.value) !== raw) slider.value = String(raw);
}

const themeMedia = window.matchMedia("(prefers-color-scheme: light)");

function effectiveTheme(value) {
  if (value === "system") return themeMedia.matches ? "light" : "dark";
  return value;
}

function applyTheme(value) {
  document.documentElement.dataset.theme = effectiveTheme(value);
  applyOpacity(settings.opacity);
}

themeMedia.addEventListener("change", () => {
  if (settings.theme === "system") applyTheme("system");
});

async function loadSettings() {
  try {
    const rows = await invoke("get_settings");
    settings.max_items = Number(rows.max_items) || 2000;
    settings.ignore_secrets = rows.ignore_secrets !== "0";
    settings.click_copy = rows.click_copy !== "0";
    settings.opacity = Number(rows.opacity) || 96;
    settings.theme = rows.theme || "dark";
    settings.paste_on_enter = rows.paste_on_enter === "1";
    settings.hotkey = rows.hotkey || "ctrl+shift+v";
    settings.quick_hotkey = rows.quick_hotkey || "ctrl+shift+b";
    settings.sync_enabled = rows.sync_enabled === "1";
    settings.sync_folder = rows.sync_folder || "";
  } catch (err) {
    console.error(err);
  }
  try {
    settings.autostart = await invoke("autostart_enabled");
  } catch {
    settings.autostart = false;
  }
  syncSettingsUI();
}

function syncSettingsUI() {
  $$("#retention button").forEach((b) =>
    b.classList.toggle("active", Number(b.dataset.value) === settings.max_items),
  );
  $("#sw-click-copy").classList.toggle("on", settings.click_copy);
  $("#sw-ignore-secrets").classList.toggle("on", settings.ignore_secrets);
  $("#sw-autostart").classList.toggle("on", !!settings.autostart);
  $("#sw-paste").classList.toggle("on", settings.paste_on_enter);
  $("#sw-sync").classList.toggle("on", settings.sync_enabled);
  const hk = $("#hotkey-value");
  if (hk) hk.textContent = formatHotkey(settings.hotkey);
  const qhk = $("#quick-hotkey-value");
  if (qhk) qhk.textContent = formatHotkey(settings.quick_hotkey);
  const qpk = $("#quick-paste-kbd");
  if (qpk) qpk.textContent = formatHotkey(settings.quick_hotkey);
  const sf = $("#sync-folder");
  if (sf && document.activeElement !== sf) sf.value = settings.sync_folder;
  refreshDriveState();
  const slider = $("#opacity");
  if (slider) slider.value = String(settings.opacity);
  applyOpacity(settings.opacity);
  $$("#theme button").forEach((b) => b.classList.toggle("active", b.dataset.themeValue === settings.theme));
  applyTheme(settings.theme);
}

async function updateStats() {
  const el = $("#settings-stats");
  try {
    const s = await invoke("stats");
    const kb = Math.max(1, Math.round(s.bytes / 1024));
    el.textContent = `${s.count} ${t.items} · ${kb} KB`;
  } catch {
    el.textContent = "";
  }
}

async function saveSetting(key, value) {
  try {
    await invoke("set_setting", { key, value });
  } catch (err) {
    console.error(err);
  }
}

$$("#retention button").forEach((b) =>
  b.addEventListener("click", () => {
    settings.max_items = Number(b.dataset.value);
    syncSettingsUI();
    saveSetting("max_items", String(settings.max_items));
  }),
);

$("#sw-click-copy").addEventListener("click", () => {
  settings.click_copy = !settings.click_copy;
  syncSettingsUI();
  saveSetting("click_copy", settings.click_copy ? "1" : "0");
});

$("#sw-ignore-secrets").addEventListener("click", () => {
  settings.ignore_secrets = !settings.ignore_secrets;
  syncSettingsUI();
  saveSetting("ignore_secrets", settings.ignore_secrets ? "1" : "0");
});

$("#sw-autostart").addEventListener("click", async () => {
  try {
    await invoke("set_autostart", { enabled: !settings.autostart });
    settings.autostart = await invoke("autostart_enabled");
  } catch (err) {
    console.error(err);
  }
  syncSettingsUI();
});

let opacityTimer;
$("#opacity").addEventListener("input", (e) => {
  const value = Number(e.target.value);
  settings.opacity = value;
  applyOpacity(value);
  clearTimeout(opacityTimer);
  opacityTimer = setTimeout(() => saveSetting("opacity", String(value)), 180);
});

$$("#theme button").forEach((b) =>
  b.addEventListener("click", () => {
    settings.theme = b.dataset.themeValue;
    syncSettingsUI();
    saveSetting("theme", settings.theme);
  }),
);

let confirmTimer;
$("#clear-btn").addEventListener("click", async () => {
  const btn = $("#clear-btn");
  if (!btn.classList.contains("danger-armed")) {
    btn.classList.add("danger-armed");
    btn.textContent = t.confirmClear;
    confirmTimer = setTimeout(() => {
      btn.classList.remove("danger-armed");
      btn.textContent = t.clearHistory;
    }, 2500);
    return;
  }
  clearTimeout(confirmTimer);
  btn.classList.remove("danger-armed");
  btn.textContent = t.clearHistory;
  try {
    await invoke("clear_clips");
    state.animate = true;
    await load();
  } catch (err) {
    console.error(err);
  }
  updateStats();
});

/* ───────── عارض النص الكامل ───────── */
const viewerEl = $("#viewer");
const viewerBody = $("#viewer-body");
let viewerClip = null;
let viewerSeq = 0;
let viewerText = "";
let viewerTransformed = false;

async function openViewer(clip) {
  if (!clip) return;
  const seq = ++viewerSeq;
  try {
    const full = await invoke("get_clip", { id: clip.id });
    if (seq !== viewerSeq) return; // أُغلق العارض أو فُتح عنصر آخر أثناء الانتظار
    viewerClip = clip;
    const viewerImg = $("#viewer-img");
    if (clip.kind === "image") {
      viewerBody.classList.add("hidden");
      viewerImg.classList.remove("hidden");
      viewerImg.src = full;
      $("#transforms").classList.add("hidden");
    } else {
      viewerImg.classList.add("hidden");
      viewerBody.classList.remove("hidden");
      viewerText = full;
      viewerTransformed = false;
      viewerBody.textContent = full;
      viewerBody.dataset.kind = clip.kind;
      viewerBody.dir = clip.kind === "code" ? "ltr" : "auto";
      viewerBody.scrollTop = 0;
      $("#transforms").classList.remove("hidden");
    }
    $("#viewer-chip").innerHTML = ICONS[clip.kind] || ICONS.text;
    $("#viewer-type").textContent = t.types[clip.kind] || t.types.text;
    $("#viewer-time").textContent = relTime(clip.created);
    $("#viewer-len").textContent = clip.kind === "image" ? "" : `${clip.len ?? 0} ${t.chars}`;
    $(".viewer-card").dataset.kind = clip.kind;
    viewerEl.classList.remove("hidden");
  } catch (err) {
    console.error(err);
    statusEl.textContent = t.disconnected;
  }
}

function closeViewer() {
  viewerSeq++;
  viewerEl.classList.add("hidden");
  viewerClip = null;
  searchInput.focus();
}

async function copyViewer() {
  if (!viewerClip) return;
  const id = viewerClip.id;
  const transformed = viewerTransformed ? viewerText : null;
  closeViewer();
  if (transformed != null) {
    try {
      await invoke("copy_text", { text: transformed });
      showToast();
      setTimeout(hideWindow, 170);
    } catch (err) {
      console.error(err);
      statusEl.textContent = t.copyFailed;
    }
  } else {
    await copyById(id);
  }
}

$("#viewer-close").addEventListener("click", closeViewer);
$("#viewer-copy").addEventListener("click", copyViewer);
$("#viewer-copy-btn").addEventListener("click", copyViewer);
viewerEl.addEventListener("click", (e) => {
  if (e.target === viewerEl) closeViewer();
});

/* ───────── تحويلات النص ───────── */
function b64decode(s) {
  try {
    const bin = atob(s.trim());
    const bytes = Uint8Array.from(bin, (c) => c.charCodeAt(0));
    return new TextDecoder().decode(bytes);
  } catch {
    return null;
  }
}

function b64encode(s) {
  const bytes = new TextEncoder().encode(s);
  let bin = "";
  bytes.forEach((b) => (bin += String.fromCharCode(b)));
  return btoa(bin);
}

function urlDecode(s) {
  try {
    return decodeURIComponent(s);
  } catch {
    return encodeURIComponent(s);
  }
}

$$("#transforms button").forEach((btn) =>
  btn.addEventListener("click", () => {
    const kind = btn.dataset.transform;
    let out = viewerText;
    try {
      if (kind === "json") out = JSON.stringify(JSON.parse(viewerText), null, 2);
      else if (kind === "base64") out = b64decode(viewerText) ?? b64encode(viewerText);
      else if (kind === "url") out = urlDecode(viewerText);
      else if (kind === "upper") out = viewerText.toUpperCase();
      else if (kind === "lower") out = viewerText.toLowerCase();
    } catch {
      showToast(t.transformFailed);
      return;
    }
    viewerTransformed = true;
    viewerText = out;
    viewerBody.textContent = out;
    viewerBody.scrollTop = 0;
  }),
);

/* ───────── أزرار النافذة ───────── */
$("#win-min").addEventListener("click", () => invoke("minimize_window").catch(console.error));
$("#win-close").addEventListener("click", hideWindow);

/* ───────── تحريك النافذة بالسحب ───────── */
function enableDrag(el) {
  if (!el) return;
  el.addEventListener("mousedown", (e) => {
    if (e.button !== 0) return;
    if (e.target.closest("button, input, a")) return;
    invoke("start_dragging").catch(() => {});
  });
}

enableDrag(document.querySelector(".titlebar"));
enableDrag(document.querySelector(".brand"));

/* ───────── البحث الزمني ───────── */
$("#range").addEventListener("change", (e) => {
  state.range = e.target.value;
  load({ resetSelection: true });
});

/* ───────── اللصق المباشر ───────── */
$("#sw-paste").addEventListener("click", () => {
  settings.paste_on_enter = !settings.paste_on_enter;
  syncSettingsUI();
  saveSetting("paste_on_enter", settings.paste_on_enter ? "1" : "0");
});

/* ───────── الاختصارات ───────── */
let hotkeyTarget = null;

function formatHotkey(combo) {
  return String(combo || "")
    .split("+")
    .map((p) => (p.length === 1 ? p.toUpperCase() : p.charAt(0).toUpperCase() + p.slice(1)))
    .join(" + ");
}

function startHotkeyCapture(button, valueEl, command, current, onSaved) {
  hotkeyTarget = { button, valueEl, command, current, onSaved };
  button.classList.add("capturing");
  valueEl.textContent = t.pressKeys;
}

$("#hotkey-btn").addEventListener("click", () =>
  startHotkeyCapture($("#hotkey-btn"), $("#hotkey-value"), "set_hotkey", settings.hotkey, (v) => (settings.hotkey = v)),
);

$("#quick-hotkey-btn").addEventListener("click", () =>
  startHotkeyCapture(
    $("#quick-hotkey-btn"),
    $("#quick-hotkey-value"),
    "set_quick_hotkey",
    settings.quick_hotkey,
    (v) => (settings.quick_hotkey = v),
  ),
);

async function checkQuickPaste() {
  const hint = $("#quick-paste-hint");
  if (!hint) return;
  try {
    const active = await invoke("quick_paste_active");
    hint.textContent = active ? t.quickPasteSub : t.hotkeyFailed;
    hint.classList.toggle("warn", !active);
  } catch {}
}

document.addEventListener(
  "keydown",
  async (e) => {
    if (!hotkeyTarget) return;
    e.preventDefault();
    e.stopPropagation();

    const target = hotkeyTarget;

    if (e.key === "Escape") {
      hotkeyTarget = null;
      target.button.classList.remove("capturing");
      target.valueEl.textContent = formatHotkey(target.current);
      return;
    }

    const mods = [];
    if (e.ctrlKey) mods.push("ctrl");
    if (e.altKey) mods.push("alt");
    if (e.shiftKey) mods.push("shift");
    if (e.metaKey) mods.push("super");
    const key = e.key.toLowerCase();
    if (["control", "alt", "shift", "meta"].includes(key)) return;
    if (!mods.length) return;

    const combo = [...mods, key === " " ? "space" : key].join("+");
    hotkeyTarget = null;
    target.button.classList.remove("capturing");
    try {
      await invoke(target.command, { hotkey: combo });
      target.onSaved(combo);
      target.valueEl.textContent = formatHotkey(combo);
      showToast(t.hotkeySaved);
      checkQuickPaste();
    } catch (err) {
      target.valueEl.textContent = formatHotkey(target.current);
      showToast(t.hotkeyFailed);
    }
  },
  true,
);

/* ───────── كلمة المرور والقفل ───────── */
let hasPassword = false;

async function refreshPasswordUI() {
  try {
    hasPassword = await invoke("has_password");
  } catch {
    hasPassword = false;
  }
  $("#password-state").textContent = hasPassword ? t.passwordOn : t.passwordOff;
  $("#password-btn").textContent = hasPassword ? t.remove : t.enable;
  $("#lock-btn").style.opacity = hasPassword ? "1" : "0.4";
}

$("#password-btn").addEventListener("click", () => {
  const editor = $("#password-editor");
  editor.classList.remove("hidden");
  const input = $("#password-input");
  input.value = "";
  input.placeholder = hasPassword ? t.currentPassword : t.newPassword;
  input.focus();
});

$("#password-save").addEventListener("click", async () => {
  const pw = $("#password-input").value;
  try {
    if (hasPassword) {
      const ok = await invoke("remove_password", { password: pw });
      if (!ok) {
        showToast(t.wrongPassword);
        return;
      }
    } else {
      await invoke("set_password", { password: pw });
    }
    $("#password-editor").classList.add("hidden");
    await refreshPasswordUI();
  } catch (err) {
    showToast(t.wrongPassword);
  }
});

const lockEl = $("#lock");

async function checkLock() {
  let locked = false;
  try {
    locked = await invoke("is_locked");
  } catch {
    locked = false;
  }
  lockEl.classList.toggle("hidden", !locked);
  if (locked) $("#lock-input").focus();
  return locked;
}

async function tryUnlock() {
  const pw = $("#lock-input").value;
  let ok = false;
  try {
    ok = await invoke("unlock", { password: pw });
  } catch {}
  if (ok) {
    $("#lock-input").value = "";
    $("#lock-error").classList.add("hidden");
    await checkLock();
    await load();
  } else {
    $("#lock-error").classList.remove("hidden");
  }
}

$("#unlock-btn").addEventListener("click", tryUnlock);
$("#lock-input").addEventListener("keydown", (e) => {
  if (e.key === "Enter") tryUnlock();
});

$("#lock-btn").addEventListener("click", async () => {
  if (!hasPassword) return;
  try {
    await invoke("lock_now");
  } catch (err) {
    console.error(err);
  }
  closeSettings();
  await checkLock();
});

/* ───────── النسخ الاحتياطي ───────── */
$("#export-btn").addEventListener("click", async () => {
  try {
    const path = await invoke("export_history");
    $("#import-path").value = path;
    showToast(t.exported);
  } catch (err) {
    console.error(err);
    showToast(t.failed);
  }
});

$("#import-btn").addEventListener("click", async () => {
  const path = $("#import-path").value.trim();
  if (!path) return;
  try {
    const n = await invoke("import_history", { path });
    showToast(`${n} ${t.imported}`);
    await load();
  } catch (err) {
    console.error(err);
    showToast(t.failed);
  }
});

/* ───────── المزامنة عبر Google Drive ───────── */
$("#sync-save").addEventListener("click", async () => {
  const folder = $("#sync-folder").value.trim();
  settings.sync_folder = folder;
  await saveSetting("sync_folder", folder);
  showToast(t.saved);
});

$("#sw-sync").addEventListener("click", async () => {
  settings.sync_enabled = !settings.sync_enabled;
  syncSettingsUI();
  await saveSetting("sync_enabled", settings.sync_enabled ? "1" : "0");
});

$("#sync-now").addEventListener("click", async () => {
  const status = $("#sync-status");
  status.textContent = "…";
  try {
    const n = await invoke("sync_now");
    status.textContent = `${n} ${t.synced}`;
    await load();
  } catch (err) {
    console.error(err);
    status.textContent = t.syncFailed;
  }
});

/* ───────── تبويبات الإعدادات ───────── */
function applySettingsTab(tabName) {
  $$("#settings-tabs button").forEach((b) => b.classList.toggle("active", b.dataset.tab === tabName));
  $$(".settings-body .setting-group").forEach((s) =>
    s.classList.toggle("hidden", s.dataset.group !== tabName),
  );
}

$$("#settings-tabs button").forEach((b) =>
  b.addEventListener("click", () => applySettingsTab(b.dataset.tab)),
);
applySettingsTab("general");

/* ───────── ربط Google Drive ───────── */
async function refreshDriveState() {
  const el = $("#drive-state");
  if (!el) return;
  el.textContent = settings.sync_folder
    ? `${t.driveConnected} ${settings.sync_folder}`
    : t.driveNotConnected;
}

$("#google-connect").addEventListener("click", async () => {
  try {
    const folder = await invoke("find_drive_folder");
    if (folder) {
      settings.sync_folder = folder;
      $("#sync-folder").value = folder;
      await saveSetting("sync_folder", folder);
      await saveSetting("sync_enabled", "1");
      settings.sync_enabled = true;
      syncSettingsUI();
      const n = await invoke("sync_now");
      await refreshDriveState();
      showToast(`${t.driveConnectedToast} · ${n} ${t.synced}`);
    } else {
      await invoke("open_url", { url: "https://www.google.com/drive/download/" });
      $("#drive-state").textContent = t.driveNotFound;
    }
  } catch (err) {
    console.error(err);
  }
});

/* ───────── الاسم ← إرسال بريد ───────── */
$("#credit").addEventListener("click", () => {
  invoke("open_url", {
    url: "https://mail.google.com/mail/?view=cm&fs=1&to=khalid7rb04@gmail.com",
  }).catch(console.error);
});

/* ───────── تنقل ───────── */
function columns() {
  const tpl = getComputedStyle(grid).gridTemplateColumns;
  return Math.max(1, tpl.split(" ").filter(Boolean).length);
}

function move(delta) {
  if (!state.clips.length) return;
  state.selected = Math.min(Math.max(state.selected + delta, 0), state.clips.length - 1);
  state.animate = false;
  render();
}

/* ───────── الأحداث ───────── */
let searchTimer;
searchInput.addEventListener("input", () => {
  clearTimeout(searchTimer);
  searchTimer = setTimeout(() => {
    state.query = searchInput.value;
    load({ resetSelection: true });
  }, 80);
});

$$(".chip").forEach((chip) => {
  chip.addEventListener("click", () => {
    $$(".chip").forEach((c) => c.classList.remove("active"));
    chip.classList.add("active");
    state.filter = chip.dataset.filter;
    updatePlaceholder();
    load({ resetSelection: true });
  });
});

grid.addEventListener("click", (e) => {
  const copyBtn = e.target.closest("[data-copy]");
  if (copyBtn) {
    e.stopPropagation();
    copyById(Number(copyBtn.dataset.copy));
    return;
  }
  const openBtn = e.target.closest("[data-open]");
  if (openBtn) {
    e.stopPropagation();
    openViewer(state.clips.find((c) => c.id === Number(openBtn.dataset.open)));
    return;
  }
  const pinBtn = e.target.closest("[data-pin]");
  if (pinBtn) {
    e.stopPropagation();
    togglePin(Number(pinBtn.dataset.pin));
    return;
  }
  const card = e.target.closest(".card");
  if (!card) return;
  state.selected = Number(card.dataset.index);
  state.animate = false;
  render();
  if (settings.click_copy) copySelected();
});

settingsBtn.addEventListener("click", openSettings);
settingsClose.addEventListener("click", closeSettings);
settingsEl.addEventListener("click", (e) => {
  if (e.target === settingsEl) closeSettings();
});
$$(".lang-btn").forEach((b) => b.addEventListener("click", () => applyLang(b.dataset.lang)));

document.addEventListener("keydown", (e) => {
  if (!lockEl.classList.contains("hidden")) return;

  if (!viewerEl.classList.contains("hidden")) {
    if (e.key === "Escape") {
      e.preventDefault();
      closeViewer();
    } else if (e.key === "Enter") {
      e.preventDefault();
      copyViewer();
    }
    return;
  }

  if (!settingsEl.classList.contains("hidden")) {
    if (e.key === "Escape") {
      e.preventDefault();
      closeSettings();
    }
    return;
  }

  if (e.key === "Escape") {
    e.preventDefault();
    if (state.query || searchInput.value) {
      clearTimeout(searchTimer);
      searchInput.value = "";
      state.query = "";
      load({ resetSelection: true });
    } else {
      hideWindow();
    }
    return;
  }

  if (e.key === "/" && document.activeElement !== searchInput) {
    e.preventDefault();
    searchInput.focus();
    return;
  }

  const inSearch = document.activeElement === searchInput;
  const onControl = document.activeElement?.closest?.("input, textarea, button, [contenteditable]");
  const rtl = document.documentElement.dir === "rtl";

  if (e.key === "Enter") {
    e.preventDefault();
    copySelected();
    return;
  }

  if (e.key === "ArrowDown") {
    e.preventDefault();
    move(columns());
  } else if (e.key === "ArrowUp") {
    e.preventDefault();
    move(-columns());
  } else if (e.key === "ArrowLeft" && !inSearch) {
    e.preventDefault();
    move(rtl ? 1 : -1);
  } else if (e.key === "ArrowRight" && !inSearch) {
    e.preventDefault();
    move(rtl ? -1 : 1);
  } else if (e.key === " " && !inSearch) {
    e.preventDefault();
    openViewer(state.clips[state.selected]);
  } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "q") {
    e.preventDefault();
    invoke("quit_app");
  } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "p") {
    e.preventDefault();
    const clip = state.clips[state.selected];
    if (clip) togglePin(clip.id);
  } else if (e.key === "Delete" || (e.key === "Backspace" && !inSearch && !onControl)) {
    e.preventDefault();
    deleteSelected();
  }
});

/* ───────── التشغيل ───────── */
applyLang(lang);
loadSettings();
refreshPasswordUI();
checkLock();
checkQuickPaste();
searchInput.focus();
load();
setInterval(() => {
  if (!window.__TAURI__) return;
  if (state.query) return;
  if (document.hidden) return;
  if (!viewerEl.classList.contains("hidden")) return;
  if (!settingsEl.classList.contains("hidden")) return;
  if (!lockEl.classList.contains("hidden")) return;
  load();
}, 600);
window.addEventListener("focus", () => load());
