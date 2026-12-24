import { api } from './api.js';
import { ICONS } from './icons.js';
import { escapeHtml } from './wm.js';

export const APP_CATALOG = [
  { id: 'files', title: 'File Manager', icon: 'files', width: 780, height: 500, category: 'System' },
  { id: 'settings', title: 'Settings', icon: 'settings', width: 840, height: 540, category: 'System' },
  { id: 'sysmon', title: 'System Monitor', icon: 'sysmon', width: 720, height: 480, category: 'System' },
  { id: 'editor', title: 'Text Editor', icon: 'editor', width: 700, height: 480, category: 'Productivity' },
  { id: 'calculator', title: 'Calculator', icon: 'calculator', width: 320, height: 430, category: 'Utilities' },
  { id: 'calendar', title: 'Calendar', icon: 'calendar', width: 420, height: 420, category: 'Utilities' },
  { id: 'clock', title: 'Clock', icon: 'clock', width: 400, height: 380, category: 'Utilities' },
  { id: 'images', title: 'Image Viewer', icon: 'images', width: 760, height: 520, category: 'Media' },
  { id: 'terminal', title: 'Terminal', icon: 'terminal', width: 680, height: 420, category: 'System' },
  { id: 'notes', title: 'Notes', icon: 'notes', width: 660, height: 460, category: 'Productivity' },
  { id: 'launcher', title: 'App Launcher', icon: 'launcher', width: 600, height: 440, category: 'System' },
  { id: 'taskmgr', title: 'Task Manager', icon: 'taskmgr', width: 560, height: 420, category: 'System' },
  { id: 'store', title: 'HIMAL App Store', icon: 'store', width: 700, height: 480, category: 'Apps' },
  { id: 'about', title: 'About HIMAL OS', icon: 'about', width: 480, height: 390, category: 'System' }
];

const SETTINGS_SECTIONS = [
  ['personalization', 'Personalization'],
  ['themes', 'Themes & Appearance'],
  ['wallpaper', 'Wallpaper Management'],
  ['display', 'Display Settings'],
  ['taskbar', 'Taskbar Settings'],
  ['startmenu', 'Start Menu Settings'],
  ['sound', 'Sound Settings'],
  ['notifications', 'Notifications'],
  ['network', 'Network Info'],
  ['bluetooth', 'Bluetooth Info'],
  ['storage', 'Storage Info'],
  ['apps', 'Applications'],
  ['startup', 'Startup Apps'],
  ['privacy', 'Privacy'],
  ['security', 'Security'],
  ['profile', 'User Profile'],
  ['language', 'Language & Region'],
  ['datetime', 'Date & Time'],
  ['accessibility', 'Accessibility'],
  ['sysinfo', 'System Info'],
  ['updates', 'Updates'],
  ['backup', 'Backup & Restore'],
  ['developer', 'Developer Settings'],
  ['about', 'About HIMAL OS']
];

function fmtBytes(bytes) {
  if (!bytes || bytes <= 0) return '0 B';
  const units = ['B', 'KB', 'MB', 'GB', 'TB'];
  const i = Math.min(units.length - 1, Math.floor(Math.log(bytes) / Math.log(1024)));
  return `${(bytes / 1024 ** i).toFixed(i === 0 ? 0 : 1)} ${units[i]}`;
}

export function renderApp(appId, bodyEl, win, ctx, payload = {}) {
  switch (appId) {
    case 'files': return renderFileManager(bodyEl, ctx);
    case 'settings': return renderSettings(bodyEl, ctx, payload.section || 'personalization');
    case 'sysmon': return renderSysMon(bodyEl, win);
    case 'editor': return renderEditor(bodyEl, ctx, payload.path || '');
    case 'calculator': return renderCalculator(bodyEl);
    case 'calendar': return renderCalendar(bodyEl);
    case 'clock': return renderClock(bodyEl, win);
    case 'images': return renderImageViewer(bodyEl, ctx);
    case 'terminal': return renderTerminal(bodyEl);
    case 'notes': return renderNotes(bodyEl, ctx);
    case 'launcher': return renderLauncher(bodyEl, ctx);
    case 'taskmgr': return renderTaskManager(bodyEl, ctx);
    case 'store': return renderAppStore(bodyEl, ctx);
    case 'about': return renderAbout(bodyEl);
    default:
      bodyEl.innerHTML = `<div class="app-pad">Unknown app: ${escapeHtml(appId)}</div>`;
  }
}

/* 1. File Manager */
function renderFileManager(bodyEl, ctx) {
  let currentPath = '';
  let selectedPath = '';

  bodyEl.innerHTML = `
    <div class="fm-layout">
      <div class="app-toolbar">
        <button class="btn" id="fm-up">↑ Up</button>
        <button class="btn" id="fm-refresh">↻ Refresh</button>
        <button class="btn" id="fm-mkdir">+ Folder</button>
        <button class="btn" id="fm-newfile">+ File</button>
        <button class="btn" id="fm-rename">Rename</button>
        <button class="btn btn-danger" id="fm-del">Delete</button>
        <input class="input" id="fm-search" placeholder="Search files..." style="margin-left:auto;width:170px" />
      </div>
      <div style="padding:6px 12px;font-size:12px;color:var(--text-secondary);border-bottom:1px solid var(--border-subtle)" id="fm-crumb">Home</div>
      <div class="fm-list" id="fm-list">Loading...</div>
    </div>
  `;

  const listEl = bodyEl.querySelector('#fm-list');
  const crumbEl = bodyEl.querySelector('#fm-crumb');

  async function load(p = currentPath) {
    currentPath = p;
    selectedPath = '';
    crumbEl.textContent = currentPath ? `Home / ${currentPath.replace(/\//g, ' / ')}` : 'Home';
    try {
      const data = await api.fsList(currentPath);
      renderRows(data.entries);
    } catch (err) {
      listEl.innerHTML = `<div class="app-pad" style="color:var(--danger)">${escapeHtml(err.message)}</div>`;
    }
  }

  function renderRows(entries) {
    if (!entries.length) {
      listEl.innerHTML = `<div class="app-pad" style="color:var(--text-secondary)">This folder is empty.</div>`;
      return;
    }
    listEl.innerHTML = `
      <div class="fm-row fm-header"><span>Name</span><span>Size</span><span>Modified</span><span>Type</span></div>
      ${entries.map((e) => `
        <div class="fm-row" data-path="${escapeHtml(e.path)}" data-dir="${e.isDirectory ? '1' : '0'}">
          <span class="fm-name">${e.isDirectory ? ICONS.folder : ICONS.file}<span>${escapeHtml(e.name)}</span></span>
          <span>${e.isDirectory ? '—' : fmtBytes(e.size)}</span>
          <span>${escapeHtml((e.mtime || '').slice(0, 16).replace('T', ' '))}</span>
          <span>${e.isDirectory ? 'Folder' : (e.ext || 'File')}</span>
        </div>
      `).join('')}
    `;
    listEl.querySelectorAll('.fm-row[data-path]').forEach((row) => {
      row.addEventListener('click', () => {
        listEl.querySelectorAll('.fm-row').forEach((r) => r.classList.remove('selected'));
        row.classList.add('selected');
        selectedPath = row.dataset.path;
      });
      row.addEventListener('dblclick', () => {
        if (row.dataset.dir === '1') {
          load(row.dataset.path);
        } else {
          ctx.openApp('editor', { path: row.dataset.path });
        }
      });
    });
  }

  bodyEl.querySelector('#fm-up').addEventListener('click', () => {
    if (!currentPath) return;
    const parts = currentPath.split('/');
    parts.pop();
    load(parts.join('/'));
  });
  bodyEl.querySelector('#fm-refresh').addEventListener('click', () => load(currentPath));
  bodyEl.querySelector('#fm-mkdir').addEventListener('click', async () => {
    const name = prompt('New folder name:');
    if (!name) return;
    try { await api.fsMkdir(currentPath, name); load(currentPath); ctx.toast('Folder created', 'success'); }
    catch (err) { ctx.toast(err.message, 'error'); }
  });
  bodyEl.querySelector('#fm-newfile').addEventListener('click', async () => {
    const name = prompt('New file name (e.g. note.txt):');
    if (!name) return;
    const rel = currentPath ? `${currentPath}/${name}` : name;
    try { await api.fsWrite(rel, ''); load(currentPath); ctx.toast('File created', 'success'); }
    catch (err) { ctx.toast(err.message, 'error'); }
  });
  bodyEl.querySelector('#fm-rename').addEventListener('click', async () => {
    if (!selectedPath) return ctx.toast('Select an item first');
    const newName = prompt('New name:');
    if (!newName) return;
    try { await api.fsRename(selectedPath, newName); load(currentPath); ctx.toast('Renamed', 'success'); }
    catch (err) { ctx.toast(err.message, 'error'); }
  });
  bodyEl.querySelector('#fm-del').addEventListener('click', async () => {
    if (!selectedPath) return ctx.toast('Select an item first');
    if (ctx.settings.security?.confirmDelete !== false && !confirm(`Delete "${selectedPath}"?`)) return;
    try { await api.fsDelete(selectedPath); load(currentPath); ctx.toast('Deleted', 'success'); }
    catch (err) { ctx.toast(err.message, 'error'); }
  });
  bodyEl.querySelector('#fm-search').addEventListener('input', async (e) => {
    const q = e.target.value.trim();
    if (!q) return load(currentPath);
    try {
      const res = await api.fsSearch(q);
      crumbEl.textContent = `Search results for "${q}"`;
      renderRows(res.results.map((r) => ({ ...r, mtime: '', ext: '' })));
    } catch (err) {
      ctx.toast(err.message, 'error');
    }
  });

  load('');
}

/* 2. Settings Center (All 24 Sections) */
function renderSettings(bodyEl, ctx, initialSection) {
  let active = initialSection;

  bodyEl.innerHTML = `
    <div class="settings-layout">
      <nav class="settings-nav" id="settings-nav">
        ${SETTINGS_SECTIONS.map(([id, label]) => `<button class="settings-nav-item" data-sec="${id}">${escapeHtml(label)}</button>`).join('')}
      </nav>
      <div class="settings-content" id="settings-content"></div>
    </div>
  `;

  const navEl = bodyEl.querySelector('#settings-nav');
  const contentEl = bodyEl.querySelector('#settings-content');

  async function show(sec) {
    active = sec;
    navEl.querySelectorAll('.settings-nav-item').forEach((b) => b.classList.toggle('active', b.dataset.sec === sec));
    const s = ctx.settings;

    if (sec === 'personalization' || sec === 'themes') {
      contentEl.innerHTML = `
        <h3 style="margin-top:0">${sec === 'themes' ? 'Themes & Appearance' : 'Personalization'}</h3>
        <div class="settings-row">
          <div class="settings-row-label"><strong>Theme</strong><small>Switch between Light and Dark glass surfaces</small></div>
          <select class="select" id="set-theme">
            <option value="dark" ${s.personalization.theme === 'dark' ? 'selected' : ''}>Dark (Fluent Glass)</option>
            <option value="light" ${s.personalization.theme === 'light' ? 'selected' : ''}>Light (Classic Aero)</option>
          </select>
        </div>
        <div class="settings-row">
          <div class="settings-row-label"><strong>Ultra-Lite Mode</strong><small>Disable glass blur and animations for maximum speed on older hardware</small></div>
          <button class="btn" id="set-ultralite">${!s.personalization.glassEffects && !s.personalization.animations ? 'Disable Ultra-Lite' : 'Enable Ultra-Lite'}</button>
        </div>
        <div class="settings-row">
          <div class="settings-row-label"><strong>Glass Effects</strong><small>Backdrop blur on windows, taskbar, and menus</small></div>
          <input type="checkbox" id="set-glass" ${s.personalization.glassEffects ? 'checked' : ''} />
        </div>
        <div class="settings-row">
          <div class="settings-row-label"><strong>Animations</strong><small>Smooth window and menu transitions</small></div>
          <input type="checkbox" id="set-anim" ${s.personalization.animations ? 'checked' : ''} />
        </div>
        <div class="settings-row">
          <div class="settings-row-label"><strong>Font Size</strong><small>UI base typography scale</small></div>
          <select class="select" id="set-font">
            <option value="small" ${s.personalization.fontSize === 'small' ? 'selected' : ''}>Small</option>
            <option value="medium" ${s.personalization.fontSize === 'medium' ? 'selected' : ''}>Medium</option>
            <option value="large" ${s.personalization.fontSize === 'large' ? 'selected' : ''}>Large</option>
          </select>
        </div>
        <div class="settings-row">
          <div class="settings-row-label"><strong>Desktop Icon Size</strong><small>Resize icons on the desktop</small></div>
          <select class="select" id="set-iconsize">
            <option value="small" ${s.desktop.iconSize === 'small' ? 'selected' : ''}>Small</option>
            <option value="medium" ${s.desktop.iconSize === 'medium' ? 'selected' : ''}>Medium</option>
            <option value="large" ${s.desktop.iconSize === 'large' ? 'selected' : ''}>Large</option>
          </select>
        </div>
      `;
      contentEl.querySelector('#set-theme').addEventListener('change', (e) => ctx.saveSettings({ personalization: { theme: e.target.value } }));
      contentEl.querySelector('#set-ultralite').addEventListener('click', () => {
        const isLite = !s.personalization.glassEffects && !s.personalization.animations;
        ctx.saveSettings({ personalization: { glassEffects: isLite, animations: isLite } });
        ctx.toast(isLite ? 'Standard visuals restored' : 'Ultra-Lite Mode enabled', 'success');
        show(sec);
      });
      contentEl.querySelector('#set-glass').addEventListener('change', (e) => ctx.saveSettings({ personalization: { glassEffects: e.target.checked } }));
      contentEl.querySelector('#set-anim').addEventListener('change', (e) => ctx.saveSettings({ personalization: { animations: e.target.checked } }));
      contentEl.querySelector('#set-font').addEventListener('change', (e) => ctx.saveSettings({ personalization: { fontSize: e.target.value } }));
      contentEl.querySelector('#set-iconsize').addEventListener('change', (e) => ctx.saveSettings({ desktop: { iconSize: e.target.value } }));
    } else if (sec === 'wallpaper') {
      contentEl.innerHTML = `<h3 style="margin-top:0">Wallpaper Management</h3><p style="color:var(--text-secondary)">Loading Nepal & Himalayan wallpapers...</p>`;
      const { wallpapers } = await api.wallpapers();
      contentEl.innerHTML = `
        <h3 style="margin-top:0">Wallpaper Management</h3>
        <div class="wallpaper-grid">
          ${wallpapers.map((w) => `
            <div class="wallpaper-thumb ${s.personalization.wallpaper === w.file ? 'active' : ''}" data-file="${escapeHtml(w.file)}">
              <img src="${escapeHtml(w.url)}" alt="${escapeHtml(w.label)}" loading="lazy" />
              <span>${escapeHtml(w.label)}</span>
            </div>
          `).join('')}
        </div>
      `;
      contentEl.querySelectorAll('.wallpaper-thumb').forEach((el) => {
        el.addEventListener('click', async () => {
          await ctx.saveSettings({ personalization: { wallpaper: el.dataset.file } });
          contentEl.querySelectorAll('.wallpaper-thumb').forEach((t) => t.classList.remove('active'));
          el.classList.add('active');
          ctx.toast('Wallpaper updated', 'success');
        });
      });
    } else if (sec === 'taskbar') {
      contentEl.innerHTML = `
        <h3 style="margin-top:0">Taskbar Settings</h3>
        <div class="settings-row">
          <div class="settings-row-label"><strong>Taskbar Position</strong><small>Bottom (Windows 7 style) or Top</small></div>
          <select class="select" id="tb-pos">
            <option value="bottom" ${s.taskbar.position === 'bottom' ? 'selected' : ''}>Bottom</option>
            <option value="top" ${s.taskbar.position === 'top' ? 'selected' : ''}>Top</option>
          </select>
        </div>
        <div class="settings-row">
          <div class="settings-row-label"><strong>Show Seconds in Clock</strong><small>Display seconds in system tray clock</small></div>
          <input type="checkbox" id="tb-sec" ${s.taskbar.showClockSeconds ? 'checked' : ''} />
        </div>
      `;
      contentEl.querySelector('#tb-pos').addEventListener('change', (e) => ctx.saveSettings({ taskbar: { position: e.target.value } }));
      contentEl.querySelector('#tb-sec').addEventListener('change', (e) => ctx.saveSettings({ taskbar: { showClockSeconds: e.target.checked } }));
    } else if (sec === 'display') {
      contentEl.innerHTML = `
        <h3 style="margin-top:0">Display Settings</h3>
        <div class="settings-row">
          <div class="settings-row-label"><strong>Night Light</strong><small>Warm color tint overlay for HIMAL OS</small></div>
          <input type="checkbox" id="disp-nl" ${s.display.nightLight ? 'checked' : ''} />
        </div>
        <div class="settings-row">
          <div class="settings-row-label"><strong>Viewport Resolution</strong><small>Current browser display area</small></div>
          <span class="badge">${window.innerWidth} × ${window.innerHeight}</span>
        </div>
      `;
      contentEl.querySelector('#disp-nl').addEventListener('change', (e) => ctx.saveSettings({ display: { nightLight: e.target.checked } }));
    } else if (sec === 'backup') {
      const { backups } = await api.listBackups();
      contentEl.innerHTML = `
        <h3 style="margin-top:0">Backup & Restore</h3>
        <p style="color:var(--text-secondary)">Create a SHA-256 verified backup of your HIMAL OS settings and notes.</p>
        <button class="btn btn-primary" id="bk-create">Create Backup Now</button>
        <div style="margin-top:14px;display:flex;flex-direction:column;gap:6px">
          ${backups.length ? backups.map((b) => `
            <div class="app-card" style="display:flex;justify-content:space-between;align-items:center">
              <div><strong>${escapeHtml(b.fileName)}</strong><br/><small style="color:var(--text-secondary)">${escapeHtml(b.mtime.slice(0, 19).replace('T', ' '))} • ${fmtBytes(b.size)}</small></div>
              <button class="btn" data-restore="${escapeHtml(b.fileName)}">Restore</button>
            </div>
          `).join('') : '<small style="color:var(--text-secondary)">No backups yet.</small>'}
        </div>
      `;
      contentEl.querySelector('#bk-create').addEventListener('click', async () => {
        const res = await api.createBackup('manual');
        ctx.toast(`Backup created (${res.sha256.slice(0, 10)}...)`, 'success');
        show('backup');
      });
      contentEl.querySelectorAll('[data-restore]').forEach((btn) => {
        btn.addEventListener('click', async () => {
          try {
            const res = await api.restoreBackup(btn.dataset.restore);
            ctx.applySettings(res.settings);
            ctx.toast('Backup restored & verified', 'success');
          } catch (err) {
            ctx.toast(err.message, 'error');
          }
        });
      });
    } else if (sec === 'security' || sec === 'privacy') {
      contentEl.innerHTML = `
        <h3 style="margin-top:0">${sec === 'security' ? 'Security' : 'Privacy'}</h3>
        <div class="settings-row">
          <div class="settings-row-label"><strong>Confirm before deleting files</strong><small>Prevents accidental file removal</small></div>
          <input type="checkbox" id="sec-del" ${s.security.confirmDelete ? 'checked' : ''} />
        </div>
        <div class="settings-row">
          <div class="settings-row-label"><strong>Sandboxed File Manager</strong><small>Enforced on backend (cannot be disabled from UI)</small></div>
          <span class="badge">Enabled</span>
        </div>
        <div class="settings-row">
          <div class="settings-row-label"><strong>Telemetry</strong><small>HIMAL OS collects zero telemetry</small></div>
          <span class="badge">Off</span>
        </div>
      `;
      contentEl.querySelector('#sec-del').addEventListener('change', (e) => ctx.saveSettings({ security: { confirmDelete: e.target.checked } }));
    } else if (sec === 'sysinfo' || sec === 'storage' || sec === 'network') {
      const info = await api.sysinfo();
      contentEl.innerHTML = `
        <h3 style="margin-top:0">${sec === 'storage' ? 'Storage Info' : sec === 'network' ? 'Network Info' : 'System Info'}</h3>
        <div class="app-card">
          <div><strong>Host:</strong> ${escapeHtml(info.hostname)} (${escapeHtml(info.platform)} ${escapeHtml(info.arch)})</div>
          <div><strong>CPU:</strong> ${escapeHtml(info.cpu.model)} (${info.cpu.cores} cores)</div>
          <div><strong>Memory:</strong> ${fmtBytes(info.memory.usedBytes)} / ${fmtBytes(info.memory.totalBytes)} (${info.memory.usedPercent}%)</div>
          ${info.disk ? `<div><strong>Disk:</strong> ${fmtBytes(info.disk.usedBytes)} / ${fmtBytes(info.disk.totalBytes)} (${info.disk.usedPercent}%)</div>` : ''}
          <div><strong>Interfaces:</strong> ${info.network.interfaces.map((i) => `${escapeHtml(i.name)}: ${escapeHtml(i.address)}`).join(', ') || 'Local only'}</div>
        </div>
      `;
    } else if (sec === 'profile') {
      contentEl.innerHTML = `
        <h3 style="margin-top:0">User Profile</h3>
        <div class="settings-row">
          <div class="settings-row-label"><strong>Display Name</strong></div>
          <input class="input" id="prof-name" value="${escapeHtml(s.profile.displayName)}" />
        </div>
        <button class="btn btn-primary" id="prof-save" style="margin-top:10px">Save Profile</button>
      `;
      contentEl.querySelector('#prof-save').addEventListener('click', () => {
        ctx.saveSettings({ profile: { displayName: contentEl.querySelector('#prof-name').value.trim() || 'HIMAL User' } });
        ctx.toast('Profile saved', 'success');
      });
    } else if (sec === 'about') {
      const info = await api.about();
      contentEl.innerHTML = `
        <h3 style="margin-top:0">About ${escapeHtml(info.name)}</h3>
        <div class="app-card">
          <p><strong>Version:</strong> ${escapeHtml(info.version)}</p>
          <p><strong>Edition:</strong> ${escapeHtml(info.edition)}</p>
          <p><strong>Author:</strong> ${escapeHtml(info.author)}</p>
          <p><strong>License:</strong> ${escapeHtml(info.license)}</p>
        </div>
      `;
    } else {
      const label = SETTINGS_SECTIONS.find(([id]) => id === sec)?.[1] || sec;
      contentEl.innerHTML = `
        <h3 style="margin-top:0">${escapeHtml(label)}</h3>
        <div class="app-card">
          <p style="margin-top:0;color:var(--text-secondary)">This section manages HIMAL OS internal preferences. Host operating system hardware controls (such as Windows Bluetooth radios or kernel power states) are intentionally not faked here.</p>
          <button class="btn" id="sec-reset-btn">Reset all HIMAL OS settings to defaults</button>
        </div>
      `;
      contentEl.querySelector('#sec-reset-btn').addEventListener('click', async () => {
        if (!confirm('Reset all HIMAL OS settings to defaults? A backup will be created first.')) return;
        const fresh = await api.resetSettings();
        ctx.applySettings(fresh);
        ctx.toast('Settings reset (backup saved)', 'success');
      });
    }
  }

  navEl.querySelectorAll('.settings-nav-item').forEach((btn) => btn.addEventListener('click', () => show(btn.dataset.sec)));
  show(active);
}

/* 3. System Monitor */
function renderSysMon(bodyEl, win) {
  bodyEl.innerHTML = `<div class="app-pad" id="sm-root">Loading live metrics...</div>`;
  const root = bodyEl.querySelector('#sm-root');

  async function refresh() {
    try {
      const d = await api.sysinfo();
      const hrs = Math.floor(d.uptimeSeconds / 3600);
      const mins = Math.floor((d.uptimeSeconds % 3600) / 60);
      root.innerHTML = `
        <div class="app-grid-2">
          <div class="app-card">
            <div style="color:var(--text-secondary)">CPU Utilization</div>
            <div class="metric-big">${d.cpu.usagePercent}%</div>
            <div class="meter-bar"><div class="meter-fill" style="width:${d.cpu.usagePercent}%"></div></div>
            <small style="color:var(--text-secondary)">${escapeHtml(d.cpu.model)} • ${d.cpu.cores} cores</small>
          </div>
          <div class="app-card">
            <div style="color:var(--text-secondary)">Memory Utilization</div>
            <div class="metric-big">${d.memory.usedPercent}%</div>
            <div class="meter-bar"><div class="meter-fill" style="width:${d.memory.usedPercent}%;background:#10b981"></div></div>
            <small style="color:var(--text-secondary)">${fmtBytes(d.memory.usedBytes)} / ${fmtBytes(d.memory.totalBytes)}</small>
          </div>
          <div class="app-card">
            <div style="color:var(--text-secondary)">Disk Usage</div>
            <div class="metric-big">${d.disk ? `${d.disk.usedPercent}%` : 'N/A'}</div>
            ${d.disk ? `<div class="meter-bar"><div class="meter-fill" style="width:${d.disk.usedPercent}%;background:#f59e0b"></div></div><small style="color:var(--text-secondary)">${fmtBytes(d.disk.usedBytes)} / ${fmtBytes(d.disk.totalBytes)}</small>` : ''}
          </div>
          <div class="app-card">
            <div style="color:var(--text-secondary)">System Uptime</div>
            <div class="metric-big">${hrs}h ${mins}m</div>
            <small style="color:var(--text-secondary)">Host: ${escapeHtml(d.hostname)} • HIMAL PID ${d.himalProcess.pid} (${fmtBytes(d.himalProcess.rssBytes)})</small>
          </div>
        </div>
      `;
    } catch (err) {
      root.innerHTML = `<div style="color:var(--danger)">${escapeHtml(err.message)}</div>`;
    }
  }
  refresh();
  const timer = setInterval(refresh, 2500);
  win.onClose = () => clearInterval(timer);
}

/* 4. Text Editor */
function renderEditor(bodyEl, ctx, initialPath) {
  let filePath = initialPath;
  bodyEl.innerHTML = `
    <div class="fm-layout">
      <div class="app-toolbar">
        <button class="btn btn-primary" id="ed-save">Save</button>
        <button class="btn" id="ed-open">Open...</button>
        <span id="ed-status" style="font-size:12px;color:var(--text-secondary);margin-left:8px">${escapeHtml(filePath || 'Untitled.txt')}</span>
      </div>
      <textarea class="editor-textarea" id="ed-text" placeholder="Start typing..."></textarea>
    </div>
  `;
  const ta = bodyEl.querySelector('#ed-text');
  const status = bodyEl.querySelector('#ed-status');

  async function openFile(p) {
    try {
      const f = await api.fsRead(p);
      filePath = f.path;
      ta.value = f.content;
      status.textContent = f.path;
    } catch (err) { ctx.toast(err.message, 'error'); }
  }
  if (filePath) openFile(filePath);

  bodyEl.querySelector('#ed-open').addEventListener('click', () => {
    const p = prompt('Enter sandbox file path (e.g. Documents/Welcome to HIMAL OS.txt):', filePath || 'Documents/');
    if (p) openFile(p);
  });
  bodyEl.querySelector('#ed-save').addEventListener('click', async () => {
    if (!filePath) {
      const p = prompt('Save as path (e.g. Documents/notes.txt):', 'Documents/untitled.txt');
      if (!p) return;
      filePath = p;
    }
    try {
      await api.fsWrite(filePath, ta.value);
      status.textContent = `${filePath} (saved)`;
      ctx.toast('File saved', 'success');
    } catch (err) { ctx.toast(err.message, 'error'); }
  });
}

/* 5. Calculator */
function renderCalculator(bodyEl) {
  let expr = '';
  bodyEl.innerHTML = `
    <div class="calc-wrap">
      <div class="calc-display" id="calc-disp">0</div>
      <div class="calc-grid">
        ${['C','(',')','/','7','8','9','*','4','5','6','-','1','2','3','+','0','.','⌫','='].map((k) => {
          const cls = k === '=' ? 'calc-btn eq' : ['+','-','*','/'].includes(k) ? 'calc-btn op' : 'calc-btn';
          return `<button class="${cls}" data-k="${k}">${k}</button>`;
        }).join('')}
      </div>
    </div>
  `;
  const disp = bodyEl.querySelector('#calc-disp');
  bodyEl.querySelectorAll('.calc-btn').forEach((btn) => {
    btn.addEventListener('click', () => {
      const k = btn.dataset.k;
      if (k === 'C') expr = '';
      else if (k === '⌫') expr = expr.slice(0, -1);
      else if (k === '=') {
        try {
          if (!/^[0-9+\-*/().\s]+$/.test(expr)) throw new Error('Invalid');
          expr = String(Function(`"use strict"; return (${expr || 0})`)());
        } catch { expr = 'Error'; }
      } else {
        expr = (expr === 'Error' ? '' : expr) + k;
      }
      disp.textContent = expr || '0';
    });
  });
}

/* 6. Calendar */
function renderCalendar(bodyEl) {
  const now = new Date();
  let year = now.getFullYear(), month = now.getMonth();
  const months = ['January','February','March','April','May','June','July','August','September','October','November','December'];
  const approxBsYear = now.getMonth() > 3 || (now.getMonth() === 3 && now.getDate() >= 14) ? now.getFullYear() + 57 : now.getFullYear() + 56;
  function draw() {
    const first = new Date(year, month, 1).getDay();
    const days = new Date(year, month + 1, 0).getDate();
    bodyEl.innerHTML = `
      <div class="app-pad">
        <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:8px">
          <button class="btn" id="cal-prev">‹</button>
          <strong>${months[month]} ${year}</strong>
          <button class="btn" id="cal-next">›</button>
        </div>
        <div style="text-align:center;margin-bottom:10px"><span class="badge">Approx. Bikram Sambat: ${approxBsYear} BS</span></div>
        <div class="cal-grid">
          ${['Su','Mo','Tu','We','Th','Fr','Sa'].map((d) => `<div class="cal-day-hdr">${d}</div>`).join('')}
          ${Array.from({ length: first }, () => `<div class="cal-cell muted"></div>`).join('')}
          ${Array.from({ length: days }, (_, i) => {
            const d = i + 1;
            const isToday = d === now.getDate() && month === now.getMonth() && year === now.getFullYear();
            return `<div class="cal-cell ${isToday ? 'today' : ''}">${d}</div>`;
          }).join('')}
        </div>
      </div>
    `;
    bodyEl.querySelector('#cal-prev').addEventListener('click', () => { month--; if (month < 0) { month = 11; year--; } draw(); });
    bodyEl.querySelector('#cal-next').addEventListener('click', () => { month++; if (month > 11) { month = 0; year++; } draw(); });
  }
  draw();
}

/* 7. Clock */
function renderClock(bodyEl, win) {
  let swRunning = false, swSec = 0;
  bodyEl.innerHTML = `
    <div class="app-pad" style="text-align:center;display:flex;flex-direction:column;gap:14px">
      <div>
        <div id="clk-time" style="font-size:38px;font-weight:700;font-variant-numeric:tabular-nums">--:--:--</div>
        <div id="clk-date" style="color:var(--text-secondary)"></div>
      </div>
      <div class="app-card">
        <div style="font-size:12px;color:var(--text-secondary)">Stopwatch</div>
        <div id="sw-disp" style="font-size:26px;font-variant-numeric:tabular-nums;margin:6px 0">00:00:00</div>
        <button class="btn btn-primary" id="sw-toggle">Start</button>
        <button class="btn" id="sw-reset">Reset</button>
      </div>
    </div>
  `;
  const clkTime = bodyEl.querySelector('#clk-time');
  const clkDate = bodyEl.querySelector('#clk-date');
  const swDisp = bodyEl.querySelector('#sw-disp');
  const fmt = (s) => [Math.floor(s/3600), Math.floor((s%3600)/60), s%60].map((v) => String(v).padStart(2,'0')).join(':');
  const tick = () => {
    const n = new Date();
    clkTime.textContent = n.toLocaleTimeString();
    clkDate.textContent = n.toLocaleDateString(undefined, { weekday:'long', year:'numeric', month:'long', day:'numeric' });
    if (swRunning) { swSec++; swDisp.textContent = fmt(swSec); }
  };
  tick();
  const timer = setInterval(tick, 1000);
  win.onClose = () => clearInterval(timer);
  bodyEl.querySelector('#sw-toggle').addEventListener('click', (e) => {
    swRunning = !swRunning;
    e.target.textContent = swRunning ? 'Pause' : 'Start';
  });
  bodyEl.querySelector('#sw-reset').addEventListener('click', () => { swRunning = false; swSec = 0; swDisp.textContent = '00:00:00'; bodyEl.querySelector('#sw-toggle').textContent = 'Start'; });
}

/* 8. Image Viewer */
async function renderImageViewer(bodyEl, ctx) {
  bodyEl.innerHTML = `<div class="fm-layout"><div class="app-toolbar"><button class="btn" id="iv-prev">‹ Prev</button><button class="btn" id="iv-next">Next ›</button><span id="iv-label" style="margin:0 8px;font-size:12px">Loading...</span><button class="btn btn-primary" id="iv-set" style="margin-left:auto">Set as Wallpaper</button></div><div class="img-stage"><img id="iv-img" alt="Wallpaper preview" /></div></div>`;
  const { wallpapers } = await api.wallpapers();
  if (!wallpapers.length) return;
  let idx = Math.max(0, wallpapers.findIndex((w) => w.file === ctx.settings.personalization.wallpaper));
  const img = bodyEl.querySelector('#iv-img');
  const label = bodyEl.querySelector('#iv-label');
  const show = () => { img.src = wallpapers[idx].url; label.textContent = `${wallpapers[idx].label} (${idx + 1}/${wallpapers.length})`; };
  show();
  bodyEl.querySelector('#iv-prev').addEventListener('click', () => { idx = (idx - 1 + wallpapers.length) % wallpapers.length; show(); });
  bodyEl.querySelector('#iv-next').addEventListener('click', () => { idx = (idx + 1) % wallpapers.length; show(); });
  bodyEl.querySelector('#iv-set').addEventListener('click', () => {
    ctx.saveSettings({ personalization: { wallpaper: wallpapers[idx].file } });
    ctx.toast('Wallpaper updated', 'success');
  });
}

/* 9. Safe Terminal */
function renderTerminal(bodyEl) {
  bodyEl.innerHTML = `
    <div class="term-wrap">
      <div class="term-out" id="term-out">HIMAL OS Safe Terminal v0.3.0 — Type 'help' for available commands.\n</div>
      <div class="term-in-row">
        <span class="term-prompt">himal@himalos:~$</span>
        <input class="term-input" id="term-in" autocomplete="off" spellcheck="false" />
      </div>
    </div>
  `;
  const out = bodyEl.querySelector('#term-out');
  const inp = bodyEl.querySelector('#term-in');
  inp.addEventListener('keydown', async (e) => {
    if (e.key !== 'Enter') return;
    const cmd = inp.value;
    inp.value = '';
    out.textContent += `\nhimal@himalos:~$ ${cmd}\n`;
    try {
      const res = await api.termExec(cmd);
      if (res.clear) out.textContent = '';
      else if (res.output) out.textContent += `${res.output}\n`;
    } catch (err) {
      out.textContent += `Error: ${err.message}\n`;
    }
    out.scrollTop = out.scrollHeight;
  });
  setTimeout(() => inp.focus(), 50);
}

/* 10. Notes */
function renderNotes(bodyEl, ctx) {
  let notes = structuredClone(ctx.settings.notes || []);
  let activeId = notes[0]?.id || null;

  bodyEl.innerHTML = `
    <div class="notes-layout">
      <div class="notes-sidebar">
        <button class="btn btn-primary" id="nt-add">+ New Note</button>
        <div id="nt-list" style="display:flex;flex-direction:column;gap:4px;margin-top:6px"></div>
      </div>
      <div style="display:flex;flex-direction:column;height:100%">
        <div class="app-toolbar">
          <input class="input" id="nt-title" placeholder="Note title" style="flex:1" />
          <button class="btn btn-primary" id="nt-save">Save</button>
          <button class="btn btn-danger" id="nt-del">Delete</button>
        </div>
        <textarea class="editor-textarea" id="nt-body" placeholder="Write your note..."></textarea>
      </div>
    </div>
  `;

  const listEl = bodyEl.querySelector('#nt-list');
  const titleEl = bodyEl.querySelector('#nt-title');
  const bodyTa = bodyEl.querySelector('#nt-body');

  function render() {
    listEl.innerHTML = notes.map((n) => `<button class="notes-item ${n.id === activeId ? 'active' : ''}" data-id="${escapeHtml(n.id)}">${escapeHtml(n.title || 'Untitled')}</button>`).join('');
    listEl.querySelectorAll('.notes-item').forEach((b) => b.addEventListener('click', () => { activeId = b.dataset.id; render(); }));
    const cur = notes.find((n) => n.id === activeId);
    titleEl.value = cur?.title || '';
    bodyTa.value = cur?.content || '';
  }
  async function persist() { await ctx.saveSettings({ notes }); }
  bodyEl.querySelector('#nt-add').addEventListener('click', async () => {
    const id = `note-${Date.now()}`;
    notes.unshift({ id, title: 'New Note', content: '', updatedAt: new Date().toISOString() });
    activeId = id;
    render();
    await persist();
  });
  bodyEl.querySelector('#nt-save').addEventListener('click', async () => {
    const cur = notes.find((n) => n.id === activeId);
    if (!cur) return;
    cur.title = titleEl.value.trim() || 'Untitled';
    cur.content = bodyTa.value;
    cur.updatedAt = new Date().toISOString();
    render();
    await persist();
    ctx.toast('Note saved', 'success');
  });
  bodyEl.querySelector('#nt-del').addEventListener('click', async () => {
    if (!activeId) return;
    notes = notes.filter((n) => n.id !== activeId);
    activeId = notes[0]?.id || null;
    render();
    await persist();
  });
  render();
}

/* 11. Application Launcher */
function renderLauncher(bodyEl, ctx) {
  bodyEl.innerHTML = `
    <div class="app-pad">
      <div class="app-grid-3">
        ${APP_CATALOG.filter((a) => a.id !== 'launcher').map((a) => `
          <button class="app-card" data-app="${a.id}" style="display:flex;flex-direction:column;align-items:center;gap:8px;cursor:pointer;border:1px solid var(--border-subtle);color:var(--text-primary)">
            <div style="width:40px;height:40px">${ICONS[a.icon]}</div>
            <strong>${escapeHtml(a.title)}</strong>
            <small style="color:var(--text-secondary)">${escapeHtml(a.category)}</small>
          </button>
        `).join('')}
      </div>
    </div>
  `;
  bodyEl.querySelectorAll('[data-app]').forEach((btn) => btn.addEventListener('click', () => ctx.openApp(btn.dataset.app)));
}

/* 13. Task Manager */
function renderTaskManager(bodyEl, ctx) {
  function draw() {
    const list = ctx.getOpenWindows ? ctx.getOpenWindows() : [];
    bodyEl.innerHTML = `
      <div class="fm-layout">
        <div class="app-toolbar">
          <strong>Open Windows (${list.length})</strong>
          <button class="btn" id="tm-refresh" style="margin-left:auto">↻ Refresh</button>
        </div>
        <div class="fm-list">
          ${list.length ? list.map((w) => `
            <div class="fm-row" style="grid-template-columns:1fr auto auto">
              <span class="fm-name">${ICONS[w.icon] || ICONS.about}<span>${escapeHtml(w.title)}${w.minimized ? ' (Minimized)' : ''}</span></span>
              <button class="btn" data-focus="${escapeHtml(w.id)}">Focus</button>
              <button class="btn btn-danger" data-close="${escapeHtml(w.id)}">End Task</button>
            </div>
          `).join('') : '<div class="app-pad" style="color:var(--text-secondary)">No open windows.</div>'}
        </div>
      </div>
    `;
    bodyEl.querySelector('#tm-refresh').addEventListener('click', draw);
    bodyEl.querySelectorAll('[data-focus]').forEach((b) => b.addEventListener('click', () => { ctx.focusWindow(b.dataset.focus); draw(); }));
    bodyEl.querySelectorAll('[data-close]').forEach((b) => b.addEventListener('click', () => { ctx.closeWindow(b.dataset.close); draw(); }));
  }
  draw();
}

/* 14. HIMAL App Store (Curated Debian / Flatpak Catalog) */
const STORE_APPS = [
  { name: 'Firefox', cat: 'Internet', desc: 'Fast, privacy-focused web browser.', cmd: 'flatpak install flathub org.mozilla.firefox' },
  { name: 'VLC Media Player', cat: 'Media', desc: 'Universal audio & video player.', cmd: 'flatpak install flathub org.videolan.VLC' },
  { name: 'LibreOffice', cat: 'Office', desc: 'Docs, spreadsheets, and presentations.', cmd: 'flatpak install flathub org.libreoffice.LibreOffice' },
  { name: 'GIMP', cat: 'Graphics', desc: 'Open-source image editor.', cmd: 'flatpak install flathub org.gimp.GIMP' },
  { name: 'Inkscape', cat: 'Graphics', desc: 'Vector illustration tool.', cmd: 'flatpak install flathub org.inkscape.Inkscape' },
  { name: 'Audacity', cat: 'Media', desc: 'Multi-track audio editor.', cmd: 'flatpak install flathub org.audacityteam.Audacity' },
  { name: 'VS Code', cat: 'Developer', desc: 'Code editor with extensions.', cmd: 'flatpak install flathub com.visualstudio.code' },
  { name: 'Obsidian', cat: 'Productivity', desc: 'Markdown knowledge base & notes.', cmd: 'flatpak install flathub md.obsidian.Obsidian' }
];

function renderAppStore(bodyEl, ctx) {
  bodyEl.innerHTML = `
    <div class="fm-layout">
      <div class="app-toolbar">
        <strong>HIMAL App Store</strong>
        <input class="input" id="store-q" placeholder="Search Flatpak apps..." style="margin-left:auto;width:210px" />
      </div>
      <div class="app-pad" id="store-list" style="overflow-y:auto;display:flex;flex-direction:column;gap:8px"></div>
    </div>
  `;
  const listEl = bodyEl.querySelector('#store-list');
  const draw = (q = '') => {
    const f = q.trim().toLowerCase();
    const items = f ? STORE_APPS.filter((a) => a.name.toLowerCase().includes(f) || a.cat.toLowerCase().includes(f)) : STORE_APPS;
    listEl.innerHTML = items.map((a) => `
      <div class="app-card" style="display:flex;justify-content:space-between;align-items:center;gap:12px">
        <div>
          <strong>${escapeHtml(a.name)}</strong> <span class="badge">${escapeHtml(a.cat)}</span><br/>
          <small style="color:var(--text-secondary)">${escapeHtml(a.desc)}</small>
        </div>
        <button class="btn btn-primary" data-cmd="${escapeHtml(a.cmd)}">Copy Install Cmd</button>
      </div>
    `).join('') || '<small style="color:var(--text-secondary)">No apps matched.</small>';
    listEl.querySelectorAll('[data-cmd]').forEach((b) => b.addEventListener('click', () => {
      navigator.clipboard?.writeText(b.dataset.cmd).catch(() => {});
      ctx.toast(`Install command copied: ${b.dataset.cmd}`, 'success');
    }));
  };
  bodyEl.querySelector('#store-q').addEventListener('input', (e) => draw(e.target.value));
  draw();
}

/* 12. About HIMAL OS */
async function renderAbout(bodyEl) {
  const info = await api.about().catch(() => ({ name: 'HIMAL OS', version: '0.3.0', tagline: 'Free OS. Windows 7 look. Modern support.', author: 'Khemraj Bhattarai', license: 'MIT' }));
  bodyEl.innerHTML = `
    <div class="app-pad" style="text-align:center;display:flex;flex-direction:column;align-items:center;gap:10px">
      <img src="/branding/logo.svg" alt="HIMAL OS Logo" style="width:68px;height:68px" />
      <h2 style="margin:0">${escapeHtml(info.name)}</h2>
      <span class="badge">Version ${escapeHtml(info.version)}</span>
      <p style="margin:4px 0;color:var(--text-secondary)">${escapeHtml(info.tagline)}</p>
      <div class="app-card" style="width:100%;text-align:left;font-size:12.5px">
        <div><strong>Design:</strong> Windows 7 Classic × Fluent Design × Glass Hybrid</div>
        <div><strong>Author:</strong> ${escapeHtml(info.author)}</div>
        <div><strong>License:</strong> ${escapeHtml(info.license)}</div>
        <div><strong>Origin:</strong> Made in Nepal • For Everyone</div>
      </div>
    </div>
  `;
}
