<p align="center"><img src="logo.png" width="160" alt="STORM TORRENT"></p>

# STORM TORRENT

Ultra-lightweight, high-speed BitTorrent client for Windows built in **Rust** on top of the **`librqbit`** engine. Designed as a modern, low-RAM, low-CPU replacement for heavy legacy clients like qBittorrent, with native desktop integration, mobile remote control, and full WebUI automation support.

---

## Key Features

- **Ultra-Lightweight Rust + `librqbit` Core**: Minimal memory footprint and low CPU usage even with dozens of active torrents, high peer counts, and saturated gigabit connections.
- **Full BitTorrent Protocol Stack**: Supports **DHT**, **PEX** (Peer Exchange), **LSD** (Local Service Discovery), **UPnP** port mapping, **uTP**, and instant **Fastresume** state persistence across restarts.
- **Selective File Downloads, File Search & HTTP Media Streaming**: Pick individual files or priorities inside any torrent, filter large file trees with live search, inspect target disk free space before downloading, and stream video/audio directly over local HTTP.
- **1G1R / 1GAR / DAT ROM Filtering & Missing-ROM Scanner**: Filter huge No-Intro, Redump, and TOSEC packs with 1G1R/1GAR region rules or `.dat` / `.xml` catalogs, and scan local folders to pick only missing ROMs automatically.
- **Batch & Inline File Renaming**: Rename individual torrent files inline or batch-rename entire file sets with custom rules and live preview before or after downloading.
- **Virtualized 11,000+ File Table & Instant Mega-Torrent Handling**: Smoothly browse and toggle 11,000+ files with zero UI lag thanks to virtualized rendering and instant non-blocking mega-torrent parsing and initialization.
- **Home Speed Profiles, Sleep Prevention & Permanent Deletion**: Switch between speed-limit profiles for home networks, keep Windows awake automatically while transfers are active, and permanently delete torrents/files bypassing the Recycle Bin.
- **8-Way Window/Modal Resizing & Custom Themed Controls**: Smooth 8-way resizing on the main window and modal dialogs, custom themed dropdown menus, and chip-based multi-select tag filtering.
- **9 STORM Themes, 13 Accents, 10 Fonts & 11 Languages**: Live switching across `MIDNIGHT`, `NIGHT (OLED)`, `DARK`, `DAY`, `FANTASY`, `CYBERPUNK`, `WARHAMMER 40K`, `ELEMENTAL`, and `STORM`, paired with 13 accent palettes, 10 UI fonts, and 11 interface languages (`ru`, `en`, `de`, `fr`, `zh`, `ko`, `ja`, `es`, `it`, `pt`, `hi`).
- **Phone / Mobile Web Remote UI with Live QR Code**: Control downloads, inspect speeds, add magnets, and manage files from any phone on your LAN by scanning the live QR code generated inside the desktop app.
- **100% qBittorrent WebUI v2 API + Native `STORM MINERVA` Integration**: Drop-in compatibility with `/api/v2/*` automation tools, indexers, and download managers, alongside built-in status and sync integration for **`STORM MINERVA`**.
- **Windows `MAX_PATH` (> 260 Chars) Support**: Native long-path handling (`\\?\` prefixes and `LongPathsEnabled` support) so deep folder trees and long release names never fail to write.
- **Windows Firewall Exclusions**: One-click or installer-managed Inbound/Outbound rules for `STORM TORRENT.exe`, BitTorrent TCP/UDP port (`51413`), and the Web/Mobile Remote port (`18090`).
- **System Associations (`magnet:` & `.torrent`)**: Registers `HKCU\Software\Classes\magnet` and `.torrent` (`STORMTORRENT.Torrent`) cleanly with instant shell notification.
- **Close-to-Tray with Themed Win32 Menu**: Custom owner-drawn dark/themed Win32 system tray menu, Windows taskbar progress indicator, and optional Portable Mode (`.portable` marker + `data/` folder).

---

## Build from Source (Low-CPU)

```powershell
$env:CARGO_BUILD_JOBS = "4"
cargo build --release
```
