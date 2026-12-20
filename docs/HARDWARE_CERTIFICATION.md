# HIMAL OS Hardware Certification

## Goal
Ensure HIMAL OS works reliably on common Nepal/home/office hardware.

## Certification levels
- **Certified**: boot, install, Wi-Fi, audio, display, keyboard/touchpad, USB, suspend/resume all pass.
- **Compatible**: works with minor issues (documented).
- **Not supported**: critical hardware fails.

## Test checklist
- [ ] Boot live USB (UEFI)
- [ ] Boot live USB (Legacy BIOS)
- [ ] Installer completes
- [ ] Display resolution correct
- [ ] Wi-Fi connects
- [ ] Bluetooth pairs
- [ ] Audio playback/mic
- [ ] Touchpad/keyboard
- [ ] USB storage
- [ ] Webcam
- [ ] Printer (if available)
- [ ] Suspend/resume
- [ ] Timezone/Nepali locale
- [ ] HIMAL App Store opens

## Report template
Use GitHub issue with:
- Model:
- CPU/RAM/Storage:
- GPU/Wi-Fi chip:
- HIMAL OS version:
- Result: Certified/Compatible/Not supported
- Notes/logs:
