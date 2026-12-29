// HIMAL-OS Desktop Shell
// प्लेटफर्म: Windows, Mac, Linux, Web, Android, iOS

class HIMALDesktopShell {
  constructor() {
    this.version = "0.5.0-alpha";
    this.platform = this.detectPlatform();
    this.modules = [];
    this.defaults = {
      desktop: { name: 'desktop', loaded: true },
      applications: { name: 'applications', loaded: true },
      settings: { name: 'settings', loaded: true }
    };
  }

  detectPlatform() {
    const ua = typeof navigator !== 'undefined' && navigator.userAgent ? navigator.userAgent : '';
    if (ua.includes('Android')) return 'Android';
    if (ua.includes('iPhone') || ua.includes('iPad')) return 'iOS';
    if (ua.includes('Mac')) return 'Mac';
    if (ua.includes('Windows')) return 'Windows';
    if (ua.includes('Linux')) return 'Linux';
    return 'Web';
  }

  async loadModule(name) {
    try {
      const response = await fetch(`./modules/${name}.js`);
      if (!response.ok) throw new Error(`HTTP ${response.status}`);
      const text = await response.text();
      const module = JSON.parse(text);
      this.modules.push(module);
      console.log(`हिमल: ${name} मोड्युल लोड भयो`);
      return module;
    } catch (err) {
      // Use the built-in fallback so the shell stays stable when a module file is missing.
      const fallback = this.defaults[name] || { name, loaded: false };
      this.modules.push(fallback);
      console.warn(`हिमल: ${name} मोड्युल फाइल भेटिएन, built-in प्रयोग भयो`);
      return fallback;
    }
  }

  async init() {
    console.log(`HIMAL-OS v${this.version} सुरु भयो - प्लेटफर्म: ${this.platform}`);
    await Promise.allSettled([
      this.loadModule('desktop'),
      this.loadModule('applications'),
      this.loadModule('settings')
    ]);
  }
}

if (typeof window !== 'undefined') {
  window.HIMALShell = new HIMALDesktopShell();
  document.addEventListener('DOMContentLoaded', () => {
    window.HIMALShell.init();
  });
}

if (typeof module !== 'undefined' && module.exports) {
  module.exports = HIMALDesktopShell;
}
