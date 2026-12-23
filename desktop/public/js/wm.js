import { ICONS } from './icons.js';

export class WindowManager {
  constructor(layerEl, { onUpdate } = {}) {
    this.layerEl = layerEl;
    this.onUpdate = onUpdate || (() => {});
    this.windows = new Map();
    this.zCounter = 20;
    this.offsetStep = 0;
  }

  getList() {
    return Array.from(this.windows.values());
  }

  getFocusedId() {
    let best = null;
    for (const w of this.windows.values()) {
      if (!w.minimized && (!best || w.z > best.z)) best = w;
    }
    return best ? best.id : null;
  }

  open({ id, appId, title, icon, width = 760, height = 500, onRender }) {
    if (this.windows.has(id)) {
      const existing = this.windows.get(id);
      existing.minimized = false;
      this.focus(id);
      return existing;
    }

    const offset = (this.offsetStep++ % 6) * 26;
    const maxW = Math.max(360, window.innerWidth - 40);
    const maxH = Math.max(260, window.innerHeight - 90);
    const w = Math.min(width, maxW);
    const h = Math.min(height, maxH);
    const left = Math.max(16, Math.min(window.innerWidth - w - 16, 110 + offset));
    const top = Math.max(16, Math.min(window.innerHeight - h - 60, 48 + offset));

    const el = document.createElement('section');
    el.className = 'window';
    el.dataset.winId = id;
    el.style.width = `${w}px`;
    el.style.height = `${h}px`;
    el.style.left = `${left}px`;
    el.style.top = `${top}px`;

    el.innerHTML = `
      <header class="window-titlebar">
        <div class="window-title">${ICONS[icon] || ICONS.about}<span>${escapeHtml(title)}</span></div>
        <div class="window-controls">
          <button class="win-btn min" title="Minimize" aria-label="Minimize">−</button>
          <button class="win-btn max" title="Maximize / Restore" aria-label="Maximize">□</button>
          <button class="win-btn close" title="Close" aria-label="Close">×</button>
        </div>
      </header>
      <div class="window-body"></div>
      <div class="window-resize" title="Resize"></div>
    `;

    this.layerEl.appendChild(el);
    const bodyEl = el.querySelector('.window-body');
    const winObj = { id, appId, title, icon, el, bodyEl, minimized: false, maximized: false, z: ++this.zCounter };
    this.windows.set(id, winObj);

    el.addEventListener('pointerdown', () => this.focus(id));
    el.querySelector('.win-btn.min').addEventListener('click', (e) => {
      e.stopPropagation();
      this.minimize(id);
    });
    el.querySelector('.win-btn.max').addEventListener('click', (e) => {
      e.stopPropagation();
      this.toggleMaximize(id);
    });
    el.querySelector('.win-btn.close').addEventListener('click', (e) => {
      e.stopPropagation();
      this.close(id);
    });
    el.querySelector('.window-titlebar').addEventListener('dblclick', () => this.toggleMaximize(id));

    this._attachDrag(winObj, el.querySelector('.window-titlebar'));
    this._attachResize(winObj, el.querySelector('.window-resize'));

    this.focus(id);
    if (onRender) onRender(bodyEl, winObj);
    this.onUpdate();
    return winObj;
  }

  focus(id) {
    const win = this.windows.get(id);
    if (!win) return;
    win.minimized = false;
    win.z = ++this.zCounter;
    win.el.style.zIndex = String(win.z);
    win.el.classList.remove('minimized');
    for (const w of this.windows.values()) {
      w.el.classList.toggle('focused', w.id === id);
    }
    this.onUpdate();
  }

  minimize(id) {
    const win = this.windows.get(id);
    if (!win) return;
    win.minimized = true;
    win.el.classList.add('minimized');
    win.el.classList.remove('focused');
    this.onUpdate();
  }

  toggleFromTaskbar(id) {
    const win = this.windows.get(id);
    if (!win) return;
    if (win.minimized || this.getFocusedId() !== id) {
      this.focus(id);
    } else {
      this.minimize(id);
    }
  }

  toggleMaximize(id) {
    const win = this.windows.get(id);
    if (!win) return;
    win.maximized = !win.maximized;
    win.el.classList.toggle('maximized', win.maximized);
    this.onUpdate();
  }

  close(id) {
    const win = this.windows.get(id);
    if (!win) return;
    if (typeof win.onClose === 'function') win.onClose();
    win.el.remove();
    this.windows.delete(id);
    this.onUpdate();
  }

  _attachDrag(win, handle) {
    let startX = 0, startY = 0, origL = 0, origT = 0, dragging = false;
    handle.addEventListener('pointerdown', (e) => {
      if (e.target.closest('.window-controls') || win.maximized) return;
      dragging = true;
      startX = e.clientX;
      startY = e.clientY;
      origL = parseFloat(win.el.style.left) || 0;
      origT = parseFloat(win.el.style.top) || 0;
      handle.setPointerCapture(e.pointerId);
    });
    handle.addEventListener('pointermove', (e) => {
      if (!dragging) return;
      const nx = Math.max(-win.el.offsetWidth + 120, Math.min(window.innerWidth - 80, origL + (e.clientX - startX)));
      const ny = Math.max(0, Math.min(window.innerHeight - 80, origT + (e.clientY - startY)));
      win.el.style.left = `${nx}px`;
      win.el.style.top = `${ny}px`;
    });
    handle.addEventListener('pointerup', (e) => {
      if (!dragging) return;
      dragging = false;
      // Windows 7 Aero Snap zones
      const margin = 12;
      if (e.clientY <= margin) {
        if (!win.maximized) this.toggleMaximize(win.id);
      } else if (e.clientX <= margin) {
        win.maximized = false;
        win.el.classList.remove('maximized');
        win.el.style.left = '0px';
        win.el.style.top = '0px';
        win.el.style.width = `${Math.floor(window.innerWidth / 2)}px`;
        win.el.style.height = `calc(100vh - var(--taskbar-height))`;
        this.onUpdate();
      } else if (e.clientX >= window.innerWidth - margin) {
        win.maximized = false;
        win.el.classList.remove('maximized');
        win.el.style.left = `${Math.floor(window.innerWidth / 2)}px`;
        win.el.style.top = '0px';
        win.el.style.width = `${Math.ceil(window.innerWidth / 2)}px`;
        win.el.style.height = `calc(100vh - var(--taskbar-height))`;
        this.onUpdate();
      }
    });
  }

  _attachResize(win, handle) {
    let startX = 0, startY = 0, origW = 0, origH = 0, resizing = false;
    handle.addEventListener('pointerdown', (e) => {
      if (win.maximized) return;
      e.stopPropagation();
      resizing = true;
      startX = e.clientX;
      startY = e.clientY;
      origW = win.el.offsetWidth;
      origH = win.el.offsetHeight;
      handle.setPointerCapture(e.pointerId);
    });
    handle.addEventListener('pointermove', (e) => {
      if (!resizing) return;
      win.el.style.width = `${Math.max(320, origW + (e.clientX - startX))}px`;
      win.el.style.height = `${Math.max(220, origH + (e.clientY - startY))}px`;
    });
    handle.addEventListener('pointerup', () => { resizing = false; });
  }
}

export function escapeHtml(str) {
  return String(str ?? '')
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}
