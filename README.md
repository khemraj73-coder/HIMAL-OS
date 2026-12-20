# HIMAL OS (Windows 7 Personal-Use Customization Project)

**Goal:** Windows 7 जस्तै हल्का (light/fast) + practical modern support थपिएको personal-use customized Windows 7 setup.

> यो project ले **तपाईंको आफ्नै legally licensed Windows 7 SP1 ISO** लाई customize गर्नका लागि scripts/config दिन्छ।  
> **यहाँ कुनै Windows ISO, product key, activation/crack, वा pirated सामग्री छैन।**

## के गर्छ

- अनावश्यक components हटाएर हल्का बनाउने (debloat)
- Performance/service tweaks (low RAM/old PC friendly)
- Updates/drivers/runtime integration को workflow (DISM)
- Post-install setup script (browser/runtime/basic apps setup helpers)
- Unattended install template (`autounattend.xml`)

## "Windows 11 जस्तै सबै support" को practical मतलब

Windows 7 EOL भएकाले Win11 को सबै native feature (नयाँ kernel, WDDM/DirectX modern stack, TPM/Secure Boot ecosystem, official vendor support) सम्भव छैन। तर personal-use build मा यस्ता चीजहरू थप्न सकिन्छ:

- NVMe / USB 3.x / common storage-network drivers integration
- Latest available Windows 7-compatible security updates/rollups (तपाईंले उपलब्ध गराएको package बाट)
- .NET / VC++ runtimes / DirectX runtime
- Modern browser विकल्प (Win7-compatible/build-specific) र daily-use apps post-install
- Legacy compatibility (पुराना software/game धेरै Win11 भन्दा सजिलो)

सीमाहरू: [docs/LIMITATIONS.md](docs/LIMITATIONS.md)

## Requirements

- Windows 10/11 host PC (Admin PowerShell)
- Windows ADK / DISM available (Windows built-in DISM works)
- तपाईंको आफ्नै legal **Windows 7 SP1 x64 ISO**
- USB 3 / NVMe drivers (hardware अनुसार)
- Optional: update packages (.msu/.cab)

## Project Structure

```text
HIMAL-OS/
├── config/        # remove lists, tweaks, unattend template
├── docs/          # build guide, limitations
├── post-install/  # post-install setup script
├── scripts/       # DISM-based build scripts
└── assets/        # branding/notes
```

## Quick Start (Personal Use)

1. आफ्नो Windows 7 SP1 x64 ISO extract/copy गर्नुहोस् `work\source`.
2. PowerShell (Admin) मा चलाउनुहोस्:

```powershell
Set-ExecutionPolicy Bypass -Scope Process -Force
cd .\scripts
.\Build-HimalOS.ps1 -SourceIso "D:\Win7SP1.iso" -WorkDir "D:\HIMAL-Work" -Edition "Windows 7 Ultimate"
```

3. Output ISO: `D:\HIMAL-Work\output\HIMAL-OS-Win7-x64.iso`

Details: [docs/BUILD.md](docs/BUILD.md)

## Legal / Safety

- Personal-use/customization purpose only.
- Use only a Windows license/ISO you are legally entitled to use.
- No activation bypass, no cracks, no pirated downloads.
- Windows 7 is end-of-life; use offline/isolated or with your own risk assessment.

## Name

**HIMAL OS** = तपाईंको personal lightweight Windows 7 build profile.
