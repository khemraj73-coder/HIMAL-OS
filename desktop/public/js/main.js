import { api } from './api.js';
import { ICONS } from './icons.js';
import { WindowManager, escapeHtml } from './wm.js';
import { APP_CATALOG, renderApp } from './apps.js';

const DESKTOP_ICONS = ['files', 'settings', 'sysmon', 'editor', 'terminal', 'notes', 'images', 'about'];

const state = {
  settings: null,
  notifications: []
};

const desktopEl = document.getElementById('desktop');
const desktopIconsEl = document.getElementById('desktop-icons');
const taskbarAppsEl = document.getElementById('taskbar-apps');
const startBtn = document.getElementById('start-btn');
const startMenu = document.getElementById('start-menu');
const startSearch = document.getElementById('start-search');
const startLeft = document.getElementById('start-left');
const startRight = document.getElementById('start-right');
const ctxMenu = document.getElementById('context-menu');
const clockPopover = document.getElementById('clock-popover');
const notifPopover = document.getElementById('notif-popover');
const toastContainer = document.getElementById('toast-container');

function toast(msg, type = 'info') {
  state.notifications.unshift({ msg, type, time: new Date().toLocaleTimeString() });
  state.notifications = state.notifications.slice(0, 15);
  renderNotifs();

  const el = document.createElement('div');
  el.className = `toast ${type}`;
  el.textContent = msg;
  toastContainer.appendChild(el);
  setTimeout(() => el.remove(), 3500);
}

function renderNotifs() {
  const list = document.getElementById('notif-list');
  if (!state.notifications.length) {
    list.innerHTML = 'No new notifications.';
    return;
  }
  list.innerHTML = state.notifications
    .map((n) => `<div style="padding:6px 0;border-bottom:1px solid var(--border-subtle)"><div>${escapeHtml(n.msg)}</div><small style="color:var(--text-muted)">${escapeHtml(n.time)}</small></div>`)
    .join('');
}

const wm = new WindowManager(document.getElementById('windows-layer'), {
  onUpdate: renderTaskbar
});

const ctx = {
  get settings() { return state.settings; },
  applySettings,
  saveSettings: async (patch) => {
    const updated = await api.updateSettings(patch);
    applySettings(updated);
    return updated;
  },
  openApp,
  toast,
  getOpenWindows: () => wm.getList(),
  focusWindow: (id) => wm.focus(id),
  closeWindow: (id) => wm.close(id)
};

function applyLanguage(locale) {
  const isNe = locale === 'ne-NP';
  const langBtn = document.getElementById('tray-lang-btn');
  if (langBtn) langBtn.textContent = isNe ? 'ने' : 'EN';
  const startLabel = startBtn.querySelector('span');
  if (startLabel) startLabel.textContent = isNe ? 'सुरु' : 'Start';
  startSearch.placeholder = isNe ? 'एप्स खोज्नुहोस्... (Ctrl+K)' : 'Search apps and files... (Ctrl+K)';
}

function applySettings(s) {
  state.settings = s;
  const root = document.documentElement;
  root.setAttribute('data-theme', s.personalization?.theme || 'dark');
  root.setAttribute('data-glass', s.personalization?.glassEffects === false ? 'off' : 'on');
  root.setAttribute('data-animations', s.personalization?.animations === false ? 'off' : 'on');
  root.setAttribute('data-font-size', s.personalization?.fontSize || 'medium');
  root.setAttribute('data-icon-size', s.desktop?.iconSize || 'medium');
  root.setAttribute('data-taskbar-pos', s.taskbar?.position || 'bottom');
  root.setAttribute('data-night-light', s.display?.nightLight ? 'on' : 'off');
  applyLanguage(s.language?.locale || 'en-US');
  if (s.personalization?.wallpaper) {
    desktopEl.style.backgroundImage = `url('/wallpapers/${encodeURIComponent(s.personalization.wallpaper)}')`;
  }
  renderStartMenu();
  renderTaskbar();
}

function openApp(appId, payload = {}) {
  const def = APP_CATALOG.find((a) => a.id === appId);
  if (!def) return;
  closeMenus();
  wm.open({
    id: `app-${def.id}`,
    appId: def.id,
    title: def.title,
    icon: def.icon,
    width: def.width,
    height: def.height,
    onRender: (bodyEl, win) => renderApp(def.id, bodyEl, win, ctx, payload)
  });
  api.recordRecentApp(def.id).catch(() => {});
}

function renderDesktopIcons() {
  desktopIconsEl.innerHTML = DESKTOP_ICONS.map((id) => {
    const app = APP_CATALOG.find((a) => a.id === id);
    if (!app) return '';
    return `
      <div class="desktop-icon" data-app="${app.id}" tabindex="0" role="button" aria-label="${escapeHtml(app.title)}">
        <div class="desktop-icon-glyph">${ICONS[app.icon]}</div>
        <div class="desktop-icon-label">${escapeHtml(app.title)}</div>
      </div>
    `;
  }).join('');

  desktopIconsEl.querySelectorAll('.desktop-icon').forEach((icon) => {
    icon.addEventListener('click', (e) => {
      e.stopPropagation();
      desktopIconsEl.querySelectorAll('.desktop-icon').forEach((i) => i.classList.remove('selected'));
      icon.classList.add('selected');
    });
    icon.addEventListener('dblclick', () => openApp(icon.dataset.app));
    icon.addEventListener('keydown', (e) => { if (e.key === 'Enter') openApp(icon.dataset.app); });
  });
}

function renderTaskbar() {
  if (!state.settings) return;
  const pinned = state.settings.taskbar?.pinnedApps || [];
  const running = wm.getList();
  const focusedId = wm.getFocusedId();
  const ids = Array.from(new Set([...pinned, ...running.map((w) => w.appId)]));

  taskbarAppsEl.innerHTML = ids.map((appId) => {
    const def = APP_CATALOG.find((a) => a.id === appId);
    if (!def) return '';
    const win = running.find((w) => w.appId === appId);
    const isActive = win && win.id === focusedId && !win.minimized;
    return `
      <button class="tb-app-btn ${win ? 'running' : ''} ${isActive ? 'active' : ''}" data-app="${def.id}" title="${escapeHtml(def.title)}">
        ${ICONS[def.icon]}
        ${win ? `<span class="tb-app-label">${escapeHtml(def.title)}</span>` : ''}
      </button>
    `;
  }).join('');

  taskbarAppsEl.querySelectorAll('.tb-app-btn').forEach((btn) => {
    btn.addEventListener('click', () => {
      const winId = `app-${btn.dataset.app}`;
      if (wm.windows.has(winId)) wm.toggleFromTaskbar(winId);
      else openApp(btn.dataset.app);
    });
  });
}

function renderStartMenu(filter = '') {
  if (!state.settings) return;
  const q = filter.trim().toLowerCase();
  const apps = q
    ? APP_CATALOG.filter((a) => a.title.toLowerCase().includes(q) || a.category.toLowerCase().includes(q))
    : APP_CATALOG;

  startLeft.innerHTML = `
    <div class="start-section-title">${q ? 'Search Results' : 'All Applications'}</div>
    ${apps.length ? apps.map((a) => `
      <button class="start-app-item" data-app="${a.id}">${ICONS[a.icon]}<span>${escapeHtml(a.title)}</span></button>
    `).join('') : '<div style="padding:10px;color:var(--text-secondary)">No matching apps.</div>'}
  `;
  startLeft.querySelectorAll('[data-app]').forEach((b) => b.addEventListener('click', () => openApp(b.dataset.app)));

  const profileName = state.settings.profile?.displayName || 'HIMAL User';
  startRight.innerHTML = `
    <div class="start-profile">
      <div class="start-avatar">${escapeHtml(profileName.slice(0, 1).toUpperCase())}</div>
      <div><strong style="display:block">${escapeHtml(profileName)}</strong><small style="color:var(--text-secondary)">HIMAL OS Desktop</small></div>
    </div>
    <button class="start-app-item" data-app="files">${ICONS.files}<span>Files</span></button>
    <button class="start-app-item" data-app="settings">${ICONS.settings}<span>Settings</span></button>
    <button class="start-app-item" data-app="sysmon">${ICONS.sysmon}<span>System Monitor</span></button>
    <button class="start-app-item" data-app="terminal">${ICONS.terminal}<span>Terminal</span></button>
    <button class="start-app-item" data-app="about">${ICONS.about}<span>About HIMAL OS</span></button>
  `;
  startRight.querySelectorAll('[data-app]').forEach((b) => b.addEventListener('click', () => openApp(b.dataset.app)));
}

function closeMenus() {
  startMenu.classList.remove('open');
  startBtn.setAttribute('aria-expanded', 'false');
  ctxMenu.classList.remove('open');
  clockPopover.classList.remove('open');
  notifPopover.classList.remove('open');
}

function updateClock() {
  const now = new Date();
  const showSec = state.settings?.taskbar?.showClockSeconds;
  document.getElementById('clock-time').textContent = now.toLocaleTimeString([], {
    hour: '2-digit', minute: '2-digit', ...(showSec ? { second: '2-digit' } : {})
  });
  document.getElementById('clock-date').textContent = now.toLocaleDateString([], { month: 'short', day: 'numeric', year: 'numeric' });
  document.getElementById('popover-full-time').textContent = now.toLocaleTimeString();
}

function renderPopoverCalendar() {
  const now = new Date();
  const months = ['January','February','March','April','May','June','July','August','September','October','November','December'];
  document.getElementById('popover-month').textContent = `${months[now.getMonth()]} ${now.getFullYear()}`;
  const first = new Date(now.getFullYear(), now.getMonth(), 1).getDay();
  const days = new Date(now.getFullYear(), now.getMonth() + 1, 0).getDate();
  document.getElementById('popover-cal-grid').innerHTML =
    ['Su','Mo','Tu','We','Th','Fr','Sa'].map((d) => `<div class="cal-day-hdr">${d}</div>`).join('') +
    Array.from({ length: first }, () => `<div class="cal-cell muted"></div>`).join('') +
    Array.from({ length: days }, (_, i) => `<div class="cal-cell ${i + 1 === now.getDate() ? 'today' : ''}">${i + 1}</div>`).join('');
}

// Event bindings
startBtn.addEventListener('click', (e) => {
  e.stopPropagation();
  const willOpen = !startMenu.classList.contains('open');
  closeMenus();
  if (willOpen) {
    startMenu.classList.add('open');
    startBtn.setAttribute('aria-expanded', 'true');
    startSearch.value = '';
    renderStartMenu('');
    setTimeout(() => startSearch.focus(), 40);
  }
});
startSearch.addEventListener('input', (e) => renderStartMenu(e.target.value));
document.getElementById('start-power-btn').addEventListener('click', () => {
  closeMenus();
  toast('Running in desktop environment mode. Host system power controls are disabled for safety.', 'info');
});

document.getElementById('tray-clock').addEventListener('click', (e) => {
  e.stopPropagation();
  const open = !clockPopover.classList.contains('open');
  closeMenus();
  if (open) { renderPopoverCalendar(); clockPopover.classList.add('open'); }
});
document.getElementById('tray-notif-btn').addEventListener('click', (e) => {
  e.stopPropagation();
  const open = !notifPopover.classList.contains('open');
  closeMenus();
  if (open) notifPopover.classList.add('open');
});
document.getElementById('tray-lang-btn').addEventListener('click', () => {
  if (!state.settings) return;
  const next = state.settings.language?.locale === 'ne-NP' ? 'en-US' : 'ne-NP';
  ctx.saveSettings({ language: { locale: next } });
});
document.getElementById('tray-theme-btn').addEventListener('click', () => {
  if (!state.settings) return;
  const next = state.settings.personalization?.theme === 'dark' ? 'light' : 'dark';
  ctx.saveSettings({ personalization: { theme: next } });
});
document.getElementById('tray-show-desktop').addEventListener('click', () => {
  const list = wm.getList();
  const anyVisible = list.some((w) => !w.minimized);
  list.forEach((w) => (anyVisible ? wm.minimize(w.id) : wm.focus(w.id)));
});
document.getElementById('notif-clear-btn').addEventListener('click', () => { state.notifications = []; renderNotifs(); });

desktopEl.addEventListener('click', () => {
  closeMenus();
  desktopIconsEl.querySelectorAll('.desktop-icon').forEach((i) => i.classList.remove('selected'));
});

desktopEl.addEventListener('contextmenu', (e) => {
  if (e.target.closest('.window')) return;
  e.preventDefault();
  closeMenus();
  ctxMenu.innerHTML = `
    <button class="ctx-item" data-act="refresh">Refresh Desktop</button>
    <button class="ctx-item" data-act="wallpaper">Change Wallpaper</button>
    <button class="ctx-item" data-act="personalize">Personalize</button>
    <div class="ctx-sep"></div>
    <button class="ctx-item" data-act="files">Open File Manager</button>
    <button class="ctx-item" data-act="terminal">Open Terminal</button>
    <div class="ctx-sep"></div>
    <button class="ctx-item" data-act="about">About HIMAL OS</button>
  `;
  ctxMenu.style.left = `${Math.min(e.clientX, window.innerWidth - 200)}px`;
  ctxMenu.style.top = `${Math.min(e.clientY, window.innerHeight - 220)}px`;
  ctxMenu.classList.add('open');
  ctxMenu.querySelectorAll('.ctx-item').forEach((item) => {
    item.addEventListener('click', () => {
      const act = item.dataset.act;
      closeMenus();
      if (act === 'refresh') { renderDesktopIcons(); toast('Desktop refreshed'); }
      else if (act === 'wallpaper') openApp('settings', { section: 'wallpaper' });
      else if (act === 'personalize') openApp('settings', { section: 'personalization' });
      else if (act === 'files') openApp('files');
      else if (act === 'terminal') openApp('terminal');
      else if (act === 'about') openApp('about');
    });
  });
});

document.addEventListener('keydown', (e) => {
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
    e.preventDefault();
    startBtn.click();
  } else if (e.altKey && e.key === 'Tab') {
    e.preventDefault();
    const list = wm.getList();
    if (list.length > 0) {
      const focused = wm.getFocusedId();
      const idx = list.findIndex((w) => w.id === focused);
      wm.focus(list[(idx + 1) % list.length].id);
    }
  } else if (e.altKey && (e.key === 'ArrowLeft' || e.key === 'ArrowRight' || e.key === 'ArrowUp')) {
    const focused = wm.getFocusedId();
    const win = focused ? wm.windows.get(focused) : null;
    if (win) {
      e.preventDefault();
      if (e.key === 'ArrowUp') {
        wm.toggleMaximize(win.id);
      } else {
        win.maximized = false;
        win.el.classList.remove('maximized');
        win.el.style.top = '0px';
        win.el.style.height = `calc(100vh - var(--taskbar-height))`;
        win.el.style.left = e.key === 'ArrowLeft' ? '0px' : `${Math.floor(window.innerWidth / 2)}px`;
        win.el.style.width = `${Math.floor(window.innerWidth / 2)}px`;
      }
    }
  } else if (e.key === 'Escape') {
    closeMenus();
  }
});

async function init() {
  renderDesktopIcons();
  updateClock();
  setInterval(updateClock, 1000);
  try {
    const settings = await api.getSettings();
    applySettings(settings);
    toast('Welcome to HIMAL OS v0.3.0', 'success');
  } catch (err) {
    toast(`Failed to load settings: ${err.message}`, 'error');
  }
}

init();
