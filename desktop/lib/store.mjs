import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { ensureDir } from './security.mjs';

export const DEFAULT_SETTINGS = {
  version: '0.3.0',
  personalization: {
    theme: 'dark', // 'dark' | 'light'
    accentColor: '#3b82f6',
    glassEffects: true,
    animations: true,
    fontSize: 'medium', // 'small' | 'medium' | 'large'
    wallpaper: '01_sagarmatha_everest_sunrise.jpg'
  },
  desktop: {
    iconSize: 'medium', // 'small' | 'medium' | 'large'
    iconSpacing: 'normal', // 'compact' | 'normal' | 'wide'
    showIcons: true,
    sortBy: 'name'
  },
  taskbar: {
    position: 'bottom', // 'bottom' | 'top'
    autoHide: false,
    showClockSeconds: false,
    pinnedApps: ['files', 'settings', 'terminal', 'notes', 'calculator', 'sysmon']
  },
  startMenu: {
    showRecent: true,
    showSuggestions: true,
    powerActionNotice: true,
    pinnedApps: ['files', 'settings', 'editor', 'terminal', 'notes', 'images', 'calendar', 'clock']
  },
  sound: {
    masterVolume: 75,
    muted: false,
    uiSounds: false
  },
  notifications: {
    enabled: true,
    doNotDisturb: false,
    showPreviews: true
  },
  display: {
    scale: 100,
    nightLight: false
  },
  privacy: {
    telemetry: false,
    saveRecentFiles: true,
    saveTerminalHistory: true
  },
  security: {
    confirmDelete: true,
    sandboxFiles: true,
    autoLockMinutes: 0
  },
  profile: {
    displayName: 'HIMAL User',
    username: 'himal',
    role: 'Desktop User'
  },
  language: {
    locale: 'en-US',
    region: 'US',
    dateFormat: 'YYYY-MM-DD',
    use24Hour: false
  },
  accessibility: {
    highContrast: false,
    reduceMotion: false,
    largerTargets: false
  },
  updates: {
    channel: 'stable',
    autoCheck: true,
    lastChecked: null
  },
  developer: {
    debugMode: false,
    showFps: false,
    logLevel: 'info'
  },
  startupApps: [
    { id: 'welcome', name: 'HIMAL Welcome', enabled: false },
    { id: 'notes', name: 'Quick Notes', enabled: false }
  ],
  recentApps: [],
  notes: [
    {
      id: 'welcome-note',
      title: 'Welcome to HIMAL OS',
      content: 'HIMAL OS v0.3.0 — Windows 7 Classic × Fluent Design × Glass Hybrid.\n\nTips:\n• Double-click desktop icons to open apps\n• Press Ctrl+K or click Start to search\n• All settings and notes persist automatically.',
      updatedAt: new Date().toISOString()
    }
  ]
};

export class HimalStore {
  constructor(dataDir) {
    this.dataDir = path.resolve(dataDir);
    this.configFile = path.join(this.dataDir, 'himal-settings.json');
    this.backupDir = path.join(this.dataDir, 'backups');
    ensureDir(this.dataDir);
    ensureDir(this.backupDir);
    this.data = this._load();
  }

  _mergeDefaults(defaults, incoming) {
    const out = structuredClone(defaults);
    if (!incoming || typeof incoming !== 'object') return out;
    for (const [k, v] of Object.entries(incoming)) {
      if (v && typeof v === 'object' && !Array.isArray(v) && out[k] && typeof out[k] === 'object' && !Array.isArray(out[k])) {
        out[k] = this._mergeDefaults(out[k], v);
      } else {
        out[k] = v;
      }
    }
    return out;
  }

  _load() {
    try {
      if (!fs.existsSync(this.configFile)) {
        const fresh = structuredClone(DEFAULT_SETTINGS);
        this._saveAtomic(fresh);
        return fresh;
      }
      const raw = fs.readFileSync(this.configFile, 'utf8');
      const parsed = JSON.parse(raw);
      return this._mergeDefaults(DEFAULT_SETTINGS, parsed);
    } catch {
      // Recover gracefully from corrupted config by keeping a backup of the corrupt file
      try {
        if (fs.existsSync(this.configFile)) {
          fs.copyFileSync(this.configFile, path.join(this.backupDir, `corrupt-${Date.now()}.json`));
        }
      } catch {
        // ignore copy error
      }
      const fresh = structuredClone(DEFAULT_SETTINGS);
      this._saveAtomic(fresh);
      return fresh;
    }
  }

  _saveAtomic(data) {
    const tmp = `${this.configFile}.tmp.${process.pid}`;
    fs.writeFileSync(tmp, JSON.stringify(data, null, 2), 'utf8');
    fs.renameSync(tmp, this.configFile);
  }

  getAll() {
    return this.data;
  }

  update(partial) {
    this.data = this._mergeDefaults(this.data, partial);
    this.data.version = DEFAULT_SETTINGS.version;
    this._saveAtomic(this.data);
    return this.data;
  }

  reset() {
    this.createBackup('pre-reset');
    this.data = structuredClone(DEFAULT_SETTINGS);
    this._saveAtomic(this.data);
    return this.data;
  }

  recordRecentApp(appId) {
    if (!this.data.privacy.saveRecentFiles) return;
    const list = (this.data.recentApps || []).filter((id) => id !== appId);
    list.unshift(appId);
    this.data.recentApps = list.slice(0, 6);
    this._saveAtomic(this.data);
  }

  createBackup(label = 'manual') {
    const safeLabel = String(label).replace(/[^a-zA-Z0-9_-]/g, '').slice(0, 32) || 'manual';
    const stamp = new Date().toISOString().replace(/[:.]/g, '-');
    const fileName = `himal-backup-${safeLabel}-${stamp}.json`;
    const serialized = JSON.stringify(this.data, null, 2);
    const sha256 = crypto.createHash('sha256').update(serialized).digest('hex');
    const envelope = {
      app: 'HIMAL OS',
      version: this.data.version,
      createdAt: new Date().toISOString(),
      sha256,
      data: this.data
    };
    fs.writeFileSync(path.join(this.backupDir, fileName), JSON.stringify(envelope, null, 2), 'utf8');
    return { fileName, sha256, createdAt: envelope.createdAt };
  }

  listBackups() {
    try {
      return fs.readdirSync(this.backupDir)
        .filter((f) => f.endsWith('.json'))
        .map((fileName) => {
          const stat = fs.statSync(path.join(this.backupDir, fileName));
          return { fileName, size: stat.size, mtime: stat.mtime.toISOString() };
        })
        .sort((a, b) => b.mtime.localeCompare(a.mtime));
    } catch {
      return [];
    }
  }

  restoreBackup(fileName) {
    const safe = path.basename(String(fileName || ''));
    const full = path.join(this.backupDir, safe);
    if (!fs.existsSync(full)) {
      const err = new Error('Backup file not found');
      err.statusCode = 404;
      throw err;
    }
    const envelope = JSON.parse(fs.readFileSync(full, 'utf8'));
    if (envelope.sha256 && envelope.data) {
      const computed = crypto.createHash('sha256').update(JSON.stringify(envelope.data, null, 2)).digest('hex');
      if (computed !== envelope.sha256) {
        const err = new Error('Backup integrity check (SHA-256) failed');
        err.statusCode = 400;
        throw err;
      }
      this.data = this._mergeDefaults(DEFAULT_SETTINGS, envelope.data);
    } else {
      this.data = this._mergeDefaults(DEFAULT_SETTINGS, envelope);
    }
    this._saveAtomic(this.data);
    return this.data;
  }
}
