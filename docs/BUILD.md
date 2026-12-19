# Build Guide (Bootstrap)

HIMAL OS is in the bootstrap phase. Build scripts and image definitions will land as the base system is selected.

## Current status

- No bootable image yet.
- This repo currently contains project definition, docs, and structure.

## Planned build prerequisites (to be confirmed)

- Linux host (or WSL2) for image builds
- `git`, `curl`, `python3`
- Container runtime (podman/docker) for reproducible builds
- QEMU for local testing

## Next build milestone

Milestone 1 will publish:
- a reproducible build script under `scripts/`
- a minimal bootable x86_64 image
- QEMU boot instructions

Track progress in [ROADMAP.md](ROADMAP.md).
