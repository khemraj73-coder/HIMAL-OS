# HIMAL-OS v0.5.0-alpha

हिमल ओएस - लाइटवेट डेस्कटप ओएस, सबै प्लेटफर्म (Windows, Mac, Linux, Web, Android, iOS) का लागि।

## नयाँ फिचर (v0.5.0-alpha)
- **HIMAL Notes** — अफलाइन नोट्स, खोज र मेटाउने सुविधा (`himal-notes`)
- **HIMAL To-Do** — कामको सूची, पूरा भएको चिन्ह लगाउने सुविधा (`himal-todo`)
- **HIMAL Timer & Stopwatch** — स्टपवाच र काउन्टडाउन टाइमर (`himal-timer`)
- **HIMAL Keyboard Shortcuts** — उपयोगी सर्टकटको सूची (`himal-shortcuts`)
- **HIMAL About** — संस्करण, प्रणाली जानकारी र रिपोर्ट (`himal-about`)
- **HIMAL USB Writer** — ISO लाई USB मा सुरक्षित रूपमा लेख्ने (`himal-usb-writer`)
- **HIMAL Power Mode** — Power saver / Balanced / Performance मोड (`himal-power-mode`)
- **HIMAL Firewall** — ufw फायरवाल जाँच र नियन्त्रण (`himal-firewall`)
- **HIMAL Driver Check** — हराएको firmware र driver समस्या रिपोर्ट (`himal-driver-check`)
- **HIMAL Default Apps** — browser, editor, PDF, file manager पूर्वनिर्धारित गर्ने (`himal-default-apps`)
- **HIMAL Calendar सुधार** — garbled नेपाली text सच्याइयो, आजको बार र मिति copy सुविधा
- **HIMAL Backup सुधार** — `--restore` बाट फिर्ता ल्याउन सकिने, cache बाहेक ब्याकअप
- **HIMAL Update सुधार** — dist-upgrade, Flatpak र firmware अपडेट, त्रुटि रिपोर्ट
- **Smoothness tuning** — zram (lz4, 50%), sysctl र inotify सीमा बढाइयो
- **Daily ISO release** — हरेक दिन नयाँ संस्करण bump गरेर ISO GitHub Release मा

## स्थिरता सुधार (Stability)
- `manifest.json` अब मान्य JSON हो (अगाडिको `//` टिप्पणी हटाइयो)।
- `desktop-shell.js` मा module नभए पनि shell बन्द हुँदैन; built-in fallback प्रयोग हुन्छ।
- `sw-update.js` मा cache एक-एक गरेर थपिन्छ; एउटा फाइल नभए पनि install असफल हुँदैन।
- `os-release` र `/etc/issue` को संस्करण `VERSION` बाट आउँछ।

## ISO build सुधार
- ISO नाम: `out/himal-os-<version>-amd64.iso` र `out/himal-os-<version>-amd64.iso.sha256`।
- Calamares installer settings Debian template अनुसार पूरा (unpackfs, grubcfg, bootloader-config, initramfs, sources-media, packages)।
- नयाँ `himal-installer` लगायत desktop/application entry; Debian को पुरानो installer entry हटाइयो।
- UEFI Secure Boot (shim-signed + signed grub) र BIOS दुवैबाट boot हुन्छ।
- ISO boot: Nepal timezone, `en_US.UTF-8` locale, serial console (QEMU smoke test को लागि)।
- Desktop/config फाइलबाट UTF-8 BOM हटाइयो; Calamares branding संस्करण `VERSION` सँग स्वचालित sync हुन्छ।
- QEMU boot smoke test ले serial log मा boot marker (`login:`) खोज्छ।
- ISO 2 GB भन्दा ठूलो भए workflow ले 1800 MB parts (`*.iso.partNN`) र `REASSEMBLE.txt` बनाएर release गर्छ।

## प्लेटफर्म सपोर्ट
| प्लेटफर्म | स्टेटस |
|----------|--------|
| Windows | PWA + डेस्कटप |
| macOS | PWA + डेस्कटप |
| Linux | PWA + डेस्कटप |
| Web | पूर्ण सपोर्ट |
| Android | PWA |
| iOS | PWA |

## स्वचालित अपडेट र दैनिक ISO
- सर्भिस वर्करले हरेक घण्टा नयाँ release जाँच गर्छ।
- GitHub Actions (`.github/workflows/build-iso.yml`) दैनिक 02:00 UTC मा:
  1. `scripts/daily-bump.sh` ले patch version बढाउँछ।
  2. `scripts/qa-smoke.sh` ले repository जाँच गर्छ।
  3. ISO बनाउँछ।
  4. `v<version>` tag सहित GitHub Release मा ISO अपलोड गर्छ।
- म्यानुअल चलाउन: Actions → **Daily ISO Release** → Run workflow।
- स्थानीय रूपमा build गर्न: [docs/BUILD.md](docs/BUILD.md)

## लोगो
दमदार 3D/होभर डिजाइनको लोगो: [लोगो हेर्नुहोस्](minis://workspace/logos/himal-os-logo.html)
