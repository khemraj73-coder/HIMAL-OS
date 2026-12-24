# Recommended Ultra-Lite Rust Replacements for HIMAL OS

This document lists well-known, lightweight, open-source **Rust** alternatives that can replace heavier native Windows or shell utilities when building native HIMAL OS packages (Windows or Linux ISO).

> **Honest Note:** Compiling and bundling native Rust binaries for Windows requires `rustc`/`cargo` and a Windows build host (or GitHub Actions `windows-latest`). The web-based `desktop/` environment in this repo uses zero-dependency Node.js/ES modules so it runs anywhere without a Rust toolchain.

| Category | Classic / Default | Recommended Rust Replacement | Why It Fits HIMAL OS |
|---|---|---|---|
| **File Manager (TUI)** | Explorer / Ranger | **yazi** (`sxyazi/yazi`) | Blazing fast async I/O, tiny memory footprint, built-in previews |
| **System / Task Monitor** | Task Manager | **bottom** (`ClementTsang/bottom`) | Cross-platform, customizable CPU/RAM/disk/network/process graphs |
| **Fast File Search** | Windows Search / `find` | **fd** (`sharkdp/fd`) | Parallel, gitignore-aware, orders of magnitude faster than `find` |
| **Text / Code Search** | `findstr` / `grep` | **ripgrep** (`BurntSushi/ripgrep`) | Ultra-fast regex search across large folders |
| **Directory Listing** | `dir` / `ls` | **eza** (`eza-community/eza`) | Modern icons, colors, and tree view |
| **File Viewer** | `type` / `cat` | **bat** (`sharkdp/bat`) | Syntax highlighting and paging in a tiny binary |
| **Command Launcher / Shell** | CMD / PowerShell | **nushell** (`nushell/nushell`) or **alacritty** (`alacritty/alacritty`) | GPU-accelerated terminal & structured shell |
| **Text Editor** | Notepad | **helix** (`helix-editor/helix`) | Fast modal editor with minimal RAM usage |
| **Disk Usage** | TreeSize / `du` | **dust** (`bootandy/dust`) | Instant visual disk-space breakdown |
| **Desktop Wrapper** | Electron | **Tauri 2** (`tauri-apps/tauri`) | Uses system WebView2/WebKitGTK instead of bundling Chromium |

## Next Steps for Native Integration

1. Add a GitHub Actions `windows-latest` job that installs Rust Stable and builds/bundles selected tools (or Tauri 2 wrapper per `docs/WINDOWS_TAURI_PACKAGING.md`).
2. Keep `desktop/` lightweight by invoking native binaries strictly through an allowlisted backend adapter—never raw shell strings from UI input.
