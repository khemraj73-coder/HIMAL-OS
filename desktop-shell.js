// HIMAL-OS New Feature: Cross-Platform Desktop Shell
// प्लेटफर्म: Windows, Mac, Linux, Web, Android, iOS

class HIMALDesktopShell {
  constructor() {
    this.version = "0.3.1-alpha";
    this.platform = this.detectPlatform();
    this.modules = [];
  }

  detectPlatform() {
    const ua = navigator.userAgent;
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
      const module = await response.json();
      this.modules.push(module);
      console.log(`हिमल: ${name} मोड्युल लोड भयो`);
      return module;
    } catch (err) {
      console.error(`मोड्युल लोड गर्न असफल: ${name}`, err);
    }
  }

  async init() {
    console.log(`HIMAL-OS v${this.version} सुरु भयो - प्लेटफर्म: ${this.platform}`);
    await this.loadModule('desktop');
    await this.loadModule('applications');
    await this.loadModule('settings');
  }
}

window.HIMALShell = new HIMALDesktopShell();
document.addEventListener('DOMContentLoaded', () => {
  window.HIMALShell.init();
});
