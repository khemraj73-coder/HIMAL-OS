# Hardware Support (Target)

This document tracks the hardware support goals for HIMAL OS. It will be updated with tested devices as builds become available.

## Target baseline (v1)

| Component | Target |
|---|---|
| CPU | x86_64 (Intel/AMD) |
| Boot | UEFI; legacy BIOS where feasible |
| RAM | 2 GB minimum target, 4 GB recommended |
| Storage | 16 GB minimum disk |
| Graphics | Intel/AMD integrated baseline; NVIDIA planned |
| Network | Common Ethernet/Wi-Fi adapters |
| Audio | HDA/USB audio |

## Support status

No official hardware compatibility list yet (pre-alpha). Once bootable images exist, tested hardware will be listed here.

## Reporting hardware results

When images are available, open an issue with:
- Device model
- CPU/GPU/Wi-Fi chip
- Boot mode (UEFI/BIOS)
- What works / what fails
- Logs or photos where relevant
