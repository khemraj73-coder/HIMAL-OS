async function request(url, options = {}) {
  const res = await fetch(url, {
    headers: { 'Content-Type': 'application/json', ...(options.headers || {}) },
    ...options
  });
  const data = await res.json().catch(() => ({}));
  if (!res.ok) {
    throw new Error(data.error || `Request failed (${res.status})`);
  }
  return data;
}

export const api = {
  health: () => request('/api/health'),
  about: () => request('/api/about'),
  wallpapers: () => request('/api/wallpapers'),
  sysinfo: () => request('/api/sysinfo'),
  getSettings: () => request('/api/settings'),
  updateSettings: (patch) => request('/api/settings', { method: 'PATCH', body: JSON.stringify(patch) }),
  resetSettings: () => request('/api/settings/reset', { method: 'POST' }),
  recordRecentApp: (appId) => request('/api/recent-app', { method: 'POST', body: JSON.stringify({ appId }) }),
  listBackups: () => request('/api/backups'),
  createBackup: (label = 'manual') => request('/api/backups', { method: 'POST', body: JSON.stringify({ label }) }),
  restoreBackup: (fileName) => request('/api/backups/restore', { method: 'POST', body: JSON.stringify({ fileName }) }),
  fsList: (p = '') => request(`/api/fs/list?path=${encodeURIComponent(p)}`),
  fsRead: (p) => request(`/api/fs/read?path=${encodeURIComponent(p)}`),
  fsWrite: (p, content) => request('/api/fs/write', { method: 'POST', body: JSON.stringify({ path: p, content }) }),
  fsMkdir: (parent, name) => request('/api/fs/mkdir', { method: 'POST', body: JSON.stringify({ parent, name }) }),
  fsRename: (p, newName) => request('/api/fs/rename', { method: 'POST', body: JSON.stringify({ path: p, newName }) }),
  fsCopy: (src, dstDir) => request('/api/fs/copy', { method: 'POST', body: JSON.stringify({ src, dstDir }) }),
  fsDelete: (p) => request('/api/fs/delete', { method: 'POST', body: JSON.stringify({ path: p }) }),
  fsSearch: (q) => request(`/api/fs/search?q=${encodeURIComponent(q)}`),
  termExec: (command) => request('/api/terminal/exec', { method: 'POST', body: JSON.stringify({ command }) })
};
