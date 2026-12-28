<p align="center">
  <img src="assets/icons/kneko-128.png" width="88" height="88" alt="Kneko" />
</p>
<h1 align="center">Kneko</h1>
<p align="center">
  A small, anime themed browser that is careful with your memory.
</p>
<p align="center">
  1.0-b7.4 &bull; Mochi (Open Sea) &middot; MIT &middot; <a href="VERSIONING.md">Versioning</a> &middot; <a href="design.md">Design</a>
</p>
<p align="center">
  <a href="https://github.com/balbuties/kneko/releases/download/v1.0.0-beta.7.4/kneko-v1.0.0-beta.7.4-windows-x64-setup.exe"><b>Download for Windows</b></a> &middot; <a href="https://github.com/balbuties/kneko/releases">All downloads</a>
</p>

Kneko is an open-source desktop browser written in Rust (`tao` + `wry`, edition 2024). Instead of bundling Chromium, it uses the web engine already installed on your system (WebView2 on Windows, WebKitGTK 4.1 on Linux, WKWebView on macOS) behind a frameless interface made of plain embedded HTML, CSS, and JavaScript. The Windows release binary is about **5.9 MB** (`lto = "fat"`, stripped, no executable packer) with no Electron, Node.js, React, bundler, telemetry, or background update daemon.

![New Tab](docs/screenshots/newtab.png)

This is Kneko Light. [Kneko for Firefox](https://github.com/balbuties/kneko-firefox) looks the same and runs Firefox extensions, but needs more memory.

## Highlights

- **Multi-part accelerated Rust downloader (`src/downloader.rs`):** the first answer of the server already brings the file, and byte-range downloads are then split into parallel workers (up to 16 connections, fixed 64 KiB buffer per worker) with dynamic work-stealing, manual redirect resilience (up to 10 hops) for CDNs, same-origin cookie isolation, transparent single-stream fallback, and zero-CPU `Condvar` pause/resume. Includes a native 368 px Downloads popover with open folder, inline search, retry, pause all, clear and double-click **Open when done**.
- **Open-canvas native error page (`kneko://error`):** replaces engine built-in error pages completely (zero Edge branding) with a plain explanation, tips you can act on, the engine's error code, real on-demand Rust network diagnostics (internet reachability, DNS resolution, TCP connect latency), and smart ad/tracker click-redirect clean target extraction.
- **Address bar that completes addresses (`src/autocomplete.rs`):** the first letters of a site you visit often are completed in place from your history and bookmarks, on this computer only. Enter accepts, Backspace gives up, and accents, input methods and pasted text are never interrupted.
- **Local statistics (`kneko://stats`):** 100% local SQLite schema v4 dashboard (`Today`, `7d`, `30d`, `All`) with zero chart libraries, zero telemetry, live Rust RAM readout, blocked/visited domain breakdowns, daily activity, time-of-day distribution, and download stats. Private Browsing is never recorded.
- **Native styled context menus:** rendered in the shared `overlay` view (zero extra WebViews) across tabs, tab groups, web pages, New Tab, and toolbar icons — right-click optional toolbar icons (Downloads, Private Window, Statistics, etc.) to hide or restore them directly from the bar or Settings.
- **Public AdBlock lists (`src/adblock.rs`):** Peter Lowe's Ad and Tracking Server List, EasyList, EasyPrivacy, uBlock Origin Filters, EasyList Cookie, and Fanboy's Annoyances in 3 selectable sizes (**Compact**, **Standard**, **Full**). Lazy-loaded binary snapshots keep idle RAM at zero, read in the background and paired with a strict same-site first-party guard, domain-only cosmetic CSS, weekly `ETag`/`304` updates, custom rules, and per-site exceptions. On Linux and macOS, sets with more than 150,000 rules are split into several native lists, so none is ignored.
- **Clean New Tab & deep customization:** a New Tab with a **pixel character in a ring of your bookmarks** (six to choose from, day and night, eyes that follow the pointer) or with only search and quick links, a **live New Tab preview** inside `Settings → New Tab page`, 10 curated pure-CSS themes plus **Custom Theme Studio** (live WCAG contrast check & JSON import/export), collapsible/resizable **Vertical Sidebar** (`Ctrl+B`), **Tab Groups** with drag-and-drop, **Split View** (`Ctrl+Alt+S`), **Tab Search** (`Ctrl+Shift+A`), **Tab Hover Cards**, **Energy Saver**, opt-in **Page Preloading** (off by default), and live `en` / `pt-BR` switching (**1,193 keys**, exact parity tested).
- **Encrypted local vault & smart login popup (`src/vault.rs`, `src/autofill.rs`):** lazy AES-256-GCM vault (key sealed with DPAPI on Windows, kept in the system keyring on Linux, or in a `0600` file on macOS and where there is no keyring) for passwords, payment methods (never stores CVV), addresses, and documents, paired with a top-right save/update and 1-click autofill popup reusing the shared `overlay` view. Strict origin matching never downgrades HTTPS to HTTP; disabled in Private Browsing; CSV import/export and dedicated `kneko://passwords`.
- **Reading view and notes (`src/reader.rs`):** <kbd>F9</kbd> shows only the article, with your text size, width and colours, and lets go of the heavy page. One click saves it as a Markdown note with its title, address and date. The page's own code never gets into the view or the note.
- **Lite mode:** tabs sleep after 2 minutes, at most 5 stay awake and nothing is loaded ahead. Your own choices come back when you turn it off.
- **Download with Prism (`src/prism.rs`):** for people who have the Prism download manager. It gets every download while it is running (Settings → Downloads turns that off), or one file from the right-click menu. It never gets your cookies.
- **In-app uninstaller (`src/uninstaller.rs`):** remove Kneko right from Settings with an explicit choice between **Keep my data** and **Delete all personal data** (Windows NSIS `/REMOVE_DATA=0|1` or detached cleanup helper for portable/Unix).

## Table of contents

- [Why Kneko](#why-kneko)
- [Installation](#installation)
- [Screenshots](#screenshots)
- [Memory use](#memory-use)
- [More features](#more-features)
- [Build from source](#build-from-source)
- [Keyboard shortcuts](#keyboard-shortcuts)
- [Where your data lives](#where-your-data-lives)
- [Security model](#security-model)
- [Project layout](#project-layout)
- [Development](#development)
- [Known limitations](#known-limitations)
- [Versioning & roadmap](#versioning--roadmap)
- [Contributing](#contributing)
- [License](#license)

## Why Kneko

| Goal | Approach |
|------|----------|
| **Low memory** | One shared engine profile across normal tabs; hidden non-audio tabs drop to low priority and suspend immediately; inactive tabs are destroyed by Memory Saver. |
| **Near-zero idle CPU & GPU** | Event-driven Rust loop (`ControlFlow::Wait`), zero idle polling timers, compositor-only transitions (`transform`/`opacity`), zero `backdrop-filter` blur (`0.04%` Rust CPU, `0%` GPU idle). |
| **Privacy without bloat** | Ad & Tracker Blocker, Resist Fingerprinting, granular API blocks, HTTPS-Only mode, tracking-parameter stripping, and ephemeral Private Browsing — injecting 0 bytes of JS for disabled protections. |
| **No runtime baggage** | Plain HTML/CSS/JS embedded at compile time; lazy-loaded SQLite, vault, adblock, and updater modules. |
| **Calm customization** | Frameless custom titlebar, 10 themes, 4 colour sets with a day and a night version, 8 cats for the window icon + Custom Theme Studio, Vertical Sidebar, modular hide/restore toolbar icons, live New Tab preview, per-site CSS/JS, and `en` / `pt-BR` / `fr` / `ru`. |

## Installation

**Windows 10 and 11:** download [the installer](https://github.com/balbuties/kneko/releases/download/v1.0.0-beta.7.4/kneko-v1.0.0-beta.7.4-windows-x64-setup.exe) and open it. It needs no administrator rights. There is also [a ZIP file](https://github.com/balbuties/kneko/releases/download/v1.0.0-beta.7.4/kneko-v1.0.0-beta.7.4-windows-x64-portable.zip) that runs without installing: unpack it and open `kneko.exe`.

Kneko has no paid signature, so Windows may say "Windows protected your PC". **More info**, then **Run anyway** opens it. `SHA256SUMS.txt` on the [download page](https://github.com/balbuties/kneko/releases) lets you check that a file is the one built here.

**Linux:** the [download page](https://github.com/balbuties/kneko/releases) has files for it too. They are built automatically and nobody has tried them by hand yet. **macOS:** there is no file yet.

Or [build it from source](#build-from-source).

On Linux, MP4 video (H.264/AAC) needs a GStreamer codec package: `gstreamer1.0-libav` (Debian, Ubuntu) or `gstreamer1-plugin-libav` (Fedora). Without it, an MP4 address is downloaded instead of played.

### Updates

Off for now: the browser never looks for a new version. New versions are on the [download page](https://github.com/balbuties/kneko/releases); installing one over the old one keeps your data. `HAS_RELEASES` in `src/branding.rs` turns the updater on.

## Screenshots

| By day, in Sakura colours | Customize: characters, day and night, light |
| :---: | :---: |
| ![By day, in Sakura colours](docs/screenshots/newtab-day.png) | ![Customize: characters, day and night, light](docs/screenshots/newtab-drawer.png) |

| Themes and colour sets | New Tab settings with a live preview |
| :---: | :---: |
| ![Themes and colour sets](docs/screenshots/settings.png) | ![New Tab settings with a live preview](docs/screenshots/settings-newtab-preview.png) |

| Tabs at the side, and the pointer as a light | Reading view (F9) |
| :---: | :---: |
| ![Tabs at the side, and the pointer as a light](docs/screenshots/sidebar.png) | ![Reading view (F9)](docs/screenshots/reader.png) |

| Ad and tracker blocker | A page that can't be reached |
| :---: | :---: |
| ![Ad and tracker blocker](docs/screenshots/shield-popover.png) | ![A page that can't be reached](docs/screenshots/error-dns.png) |

| First start | About Kneko |
| :---: | :---: |
| ![First start](docs/screenshots/welcome.png) | ![About Kneko](docs/screenshots/about.png) |

## Memory use

Measured with Kneko on a Windows laptop on 27 December 2026, with ten real websites open at once (Wikipedia, GitHub, YouTube, BBC, The Guardian and others). One run.

| Ten websites open | Memory in use (private working set) | Memory reserved (commit) |
|---|---:|---:|
| **All awake, 30 s after the last one** | `348 MB` | `1,582 MB` |
| **All awake, 3 minutes after the last one** | `383 MB` | `1,571 MB` |
| **After *Sleep now*** | `320 MB` | **`535 MB`** |

Kneko itself takes about 20 MB of that. The rest belongs to the web engine and the pages. Raw data: [`baseline-kneko-real-sites-windows.json`](benchmarks/results/baseline-kneko-real-sites-windows.json). How to measure: [`benchmarks/README.md`](benchmarks/README.md).

## More features

- **Tabs & Memory Saver:** pin, drag-reorder, duplicate, mute audio, favicons, per-site zoom, reopen closed tab stack (25), background throttling (`MemoryUsageLevel::Low` + `TrySuspend` on Windows), configurable sleep thresholds (5 / 10 / 15 / 30 min, 1 hr, never), and one-click **Sleep Inactive Tabs Now**.
- **Frameless titlebar & navigation:** custom tabs and window controls (`− □ ×`) inside `kneko://chrome` with native Windows Aero Snap / Snap Layouts / DWM shadow, unified per-tab back/forward history across internal and external pages, 80 ms-deduplicated mouse side buttons, and immediate focus restore on `Alt+Tab`.
- **Privacy Suite (`src/privacy.rs`):** **Standard**, **Strict**, and **Custom** profiles with per-site exceptions, Resist Fingerprinting (Canvas, Audio, hardware/system normalization, WebGL vendor masking), individual blocks for WebGL, WebGPU, WebRTC IP leaks, Hardware/Sensor APIs, Hyperlink Auditing/Beacons, and Clipboard/Permissions, HTTPS-Only mode (`kneko://https-warning`), URL tracking-parameter stripping, Strict Referrer, GPC (`Sec-GPC: 1`), DNT, and third-party cookie blocking.
- **Isolated Private Browsing (`src/private_mode.rs`):** ephemeral profile per private window (`Ctrl+Shift+N` or `--private`), zero writes to `storage.sqlite3`, `session.json`, or `config/`, hardened privacy defaults, automatic cleanup on close, and defensive orphan cleanup on startup.
- **Multi-profile Migration v3 (`src/migration.rs`):** auto-detects profiles from Chrome, Edge, Brave, Opera/GX, Vivaldi, Chromium, Arc (Windows), Firefox, LibreWolf, Waterfox, and Zen; scans preview counts; reads temporary read-only copies; preserves nested bookmark folders (`bookmark_folders`), history range (`days30`/`days90`/`all`), Top Sites, and search engines (`Web Data`) with one-click Undo (`import_batch_id`), plus Netscape HTML and JSON backup/restore.
- **Site Scripts & Styles (`src/userscripts.rs`):** per-domain Custom CSS and isolated JS rules with zero access to browser IPC or tokens and zero RAM cost when empty.
- **Automatic and one-click updates (off for now, `src/updater.rs`, `src/update_install.rs`):** checks GitHub Releases at each start (at most once a day with automatic updates off) using `ETag`/`304`, on the Harbor (Stable) or Open Sea (Beta) channel. **Update and restart** downloads the file for your system, checks its SHA-256, swaps it with a way back and restores tabs, groups and drafts. It works with the Windows installer and portable versions, the Linux AppImage, `.deb` and single binary, and the macOS app. No daemon, no scheduled task.
- **Internal pages:** `kneko://newtab`, `kneko://welcome`, `kneko://settings` (11 sections), `kneko://passwords`, `kneko://stats`, `kneko://bookmarks`, `kneko://history`, `kneko://downloads`, `kneko://about`, `kneko://error`, and `kneko://https-warning`.

## Build from source

### Requirements

| OS | Requirement |
|----|-------------|
| Windows | Windows 10 or 11 with the [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) (preinstalled on Windows 11). |
| Linux | WebKitGTK 4.1. Debian/Ubuntu: `sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev`. Fedora: `sudo dnf install webkit2gtk4.1-devel gtk3-devel libsoup3-devel`. |
| macOS | macOS 11 or newer (`WKWebView` is built in). |

Requires [Rust](https://rustup.rs) 1.89 or newer.

```sh
git clone https://github.com/balbuties/kneko.git
cd kneko
cargo run                 # debug build (DevTools enabled)
cargo run --release       # optimized build
cargo run -- --private    # launch straight into a Private window
cargo run -- example.com  # open an address (in the running window, if there is one)
```

Set `RUST_LOG=debug` for verbose logs.

## Keyboard shortcuts

All global shortcuts work even while a website has focus. On macOS, use <kbd>Cmd</kbd> instead of <kbd>Ctrl</kbd>.

| Shortcut | Action |
|----------|--------|
| <kbd>Ctrl</kbd>+<kbd>T</kbd> | New tab |
| <kbd>Ctrl</kbd>+<kbd>W</kbd> | Close tab |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>T</kbd> | Reopen closed tab |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>N</kbd> | New Private window |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> / <kbd>F6</kbd> | Focus and select the address bar |
| <kbd>Ctrl</kbd>+<kbd>K</kbd> | Focus search box (on New Tab) |
| <kbd>Ctrl</kbd>+<kbd>R</kbd> / <kbd>F5</kbd> | Reload |
| <kbd>Ctrl</kbd>+<kbd>F</kbd> / <kbd>F3</kbd> | Find in page |
| <kbd>Ctrl</kbd>+<kbd>+</kbd> / <kbd>Ctrl</kbd>+<kbd>-</kbd> / <kbd>Ctrl</kbd>+<kbd>0</kbd> | Zoom in / out / reset |
| <kbd>Ctrl</kbd>+<kbd>D</kbd> | Bookmark current page |
| <kbd>Ctrl</kbd>+<kbd>H</kbd> | Open History (<kbd>Cmd</kbd>+<kbd>Y</kbd> on macOS) |
| <kbd>Ctrl</kbd>+<kbd>J</kbd> | Open Downloads (<kbd>Cmd</kbd>+<kbd>Shift</kbd>+<kbd>J</kbd> on macOS) |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>O</kbd> | Open Bookmarks |
| <kbd>Ctrl</kbd>+<kbd>P</kbd> | Print |
| <kbd>Ctrl</kbd>+<kbd>Tab</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Tab</kbd> | Next / previous tab (also <kbd>Ctrl</kbd>+<kbd>PgDn</kbd> / <kbd>PgUp</kbd>) |
| <kbd>Ctrl</kbd>+<kbd>1</kbd> to <kbd>8</kbd> | Go to tab 1 to 8 |
| <kbd>Ctrl</kbd>+<kbd>9</kbd> | Go to the last tab |
| <kbd>Alt</kbd>+<kbd>←</kbd> / <kbd>Alt</kbd>+<kbd>→</kbd> | Back / forward (<kbd>Cmd</kbd>+<kbd>[</kbd> / <kbd>]</kbd> on macOS) |
| <kbd>Ctrl</kbd>+<kbd>B</kbd> | Show or hide the vertical sidebar |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>A</kbd> | Open Tab Search (open & recently closed tabs) |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>S</kbd> | Toggle Split View |
| <kbd>F9</kbd> | Reading view on or off (<kbd>Cmd</kbd>+<kbd>Alt</kbd>+<kbd>R</kbd> on macOS) |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | Open Settings |
| <kbd>F11</kbd> | Toggle fullscreen |
| <kbd>Esc</kbd> | Close open popover, menu, or find bar |

## Where your data lives

| What | File | Linux |
|------|------|-------|
| Preferences | `config.json` | `~/.config/kneko/config.json` |
| Last session | `session.json` | `~/.config/kneko/session.json` |
| Site scripts & styles (created only if used) | `userscripts.json` | `~/.config/kneko/userscripts.json` |
| History, bookmarks, folders, downloads, zoom, favicons, local stats | `storage.sqlite3` | `~/.local/share/kneko/storage.sqlite3` |
| Encrypted vault (created only when used) | `vault` table / key | OS DPAPI (Windows), system keyring (Linux), or `0600` key file (macOS, Linux without a keyring) |
| Notes (created only if used) | Markdown files | `Kneko Notes` in your documents, or the folder you pick in Settings |
| Web profile (cookies, cache) | engine data folder | `~/.local/share/kneko/web-data` |

- **Windows:** `%APPDATA%\Kneko Project\Kneko\config\` and `%LOCALAPPDATA%\Kneko Project\Kneko\data\`
- **macOS:** `~/Library/Application Support/dev.Kneko-Project.Kneko/`

All JSON files are written atomically (temp file, sync, rename) and tolerate UTF-8 BOMs. On Linux and macOS only your user can open the profile folders (`0700`), and databases, settings, session and cookies are `0600`; profiles from older versions are corrected at start.

Private windows use a temporary folder and never touch the files above. It is deleted when the window closes and when the system ends the program (sign-out, `SIGTERM`). If the program is killed, the next start deletes it.

## Security model

- Privileged commands (tabs, navigation, privacy, downloader, migration, vault, stats, uninstaller, updater, private windows) are accepted only from the top bar, the shared overlay, or internal pages with narrow per-page capability grants (`src/ipc.rs`).
- Every IPC sender identity is assigned by Rust at view creation time — never claimed by the page.
- Websites and userscripts can never invoke privileged IPC commands; websites may only forward real keyboard shortcuts (and token-verified login events) through a closure-scoped per-tab secret token.
- Internal pages are served with a strict CSP (`script-src 'self'`, `frame-ancestors 'none'`).

## Project layout

```text
assets/icons/          Pixel cat mark, Quick Link SVGs, and OS app icons (embedded via build.rs)
packaging/             Windows NSIS (/REMOVE_DATA=1|0) & portable zip, Linux .desktop/.deb/AppImage, macOS .app/.dmg
.github/workflows/     ci.yml (check/clippy/test/locale parity) and release.yml
src/
  main.rs              Entry point, orphan cleanup, multi-window tao event loop
  branding.rs          Single source of truth for product name, scheme, codename, and repo URLs
  app/                 State, command dispatch, overlay panels, internal pages, render snapshots
  config.rs            config.json (10 themes + custom, toolbar buttons, NTP prefs) & session.json
  autocomplete.rs      Which address completes what is typed in the address bar
  downloader.rs        Multi-part HTTP Range engine (work-stealing, redirects, same-origin cookies)
  adblock.rs           Public list tiers (compact/standard/full), snapshots, cosmetic CSS, ad-redirect extractor
  privacy.rs           Privacy profiles, tracking-parameter stripper, HTTPS-Only, conditional JS shields
  private_mode.rs      Ephemeral Private Browsing profiles & startup orphan cleanup
  stats.rs             100% local SQLite v4 statistics engine (no Private Mode tracking)
  vault.rs             Lazy AES-256-GCM local encrypted vault & CSV import/export
  autofill.rs          Origin-strict autofill & login/signup detector
  reader.rs            Reading view and notes: allowlisted article tree, Markdown writer
  prism.rs             Hands downloads to the Prism download manager
  energy.rs            Battery/AC-aware Energy Saver policy
  preload.rs           Opt-in preconnect / single-slot prefetch (off by default)
  startup.rs           OS autostart & startup URL sanitization
  uninstaller.rs       In-app uninstaller (Keep data vs. Delete all data)
  migration.rs         Multi-profile Chromium/Gecko importer, folders, Netscape/JSON, Undo
  updater.rs           ETag/304 GitHub Releases checker
  release_notes.rs     Release text -> short summary and highlights for the update card
  update_install.rs    Installs an update: download, SHA-256, swap with rollback, restart
  owner_only.rs        Profile folders and files only the user can open (0700 / 0600)
  loads.rs             Which page load of a tab is current (failures of replaced loads are dropped)
  userscripts.rs       Per-domain Custom CSS & isolated JS rules
  storage.rs           SQLite WAL (schema v5, cache_size=-256, mmap_size=0)
  tabs.rs, memory.rs, navigation.rs, webview.rs, protocol.rs, ipc.rs, i18n.rs
  favicons.rs, downloads.rs, zoom.rs, page_scripts.rs
  platform/            Windows (WebView2/DWM), Linux (WebKitGTK), macOS (WKWebView)
ui/
  locales/             en, pt-BR, fr & ru (1,248 keys, exact parity tested)
  shared/              tokens.css, motion.css, common.js, shortcuts.js, scene.js
  chrome/              Frameless top bar, vertical sidebar, Tab Groups, Split View, clean NTP
  vendor/              Mozilla Readability (Apache 2.0) and the script that uses it
  overlay/             Shared overlay: popovers, 368px Downloads popover, native context menus, login popups
  pages/               settings, stats, error (error.css), passwords, welcome, about, bookmarks, history, downloads, reader, https_warning, notfound
```

See [`design.md`](design.md) for the visual conventions.

## Development

```sh
cargo check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Known limitations

- **Beta status (`1.0-b7.4`):** Kneko is actively polished on the **Open Sea** channel; the installers have no paid signature, and a program that you build yourself has no commercial signature, so Windows SmartScreen or macOS Gatekeeper may show a warning.
- **macOS & Linux verification:** macOS (`WKContentRuleListStore`) and Linux (`UserContentFilterStore`, `HardwareAccelerationPolicy::OnDemand`) builds pass cross-target `cargo clippy --all-targets -- -D warnings`, but interactive benchmarks and cold-start timings still need verification on physical macOS and Linux hardware (Linux was only measured on a virtual machine without a graphics card).
- **WebView2 baseline floor:** on modern Windows, WebView2's multi-process baseline (`~102 MB` private at 0 tabs in the latest run) dominates total idle RAM even while the Rust browser process stays at `4.30 MB` idle (`5.37 MB` with 10 active tabs).
- **Reading view:** formulas are shown as TeX text, not drawn. A home page or a video page has no article, or an odd one.
- **Saved passwords:** showing, copying, editing and exporting them asks for your Windows PIN, face or finger. Without one of these set up, and on Linux and macOS, nothing asks. As in other browsers, a harmful program that runs under your own account could still read them.
- **Prism:** Windows only. Files that need you to be signed in may fail there.
- **Plain `window.open(url)`:** opens in a new tab and drops `window.opener`; sized sign-in popups keep `window.opener`.

## Versioning & roadmap

Kneko uses **Harbor** (Stable / *Latest*), **Open Sea** (Beta & RC / *Pre-release*), and future **Storm** (Nightly) channels with a codename for each line of versions, backed by SemVer 2.0.0. See [`VERSIONING.md`](VERSIONING.md).

- **Current — `1.0-b7.4` (Mochi, `1.0.0-beta.7.4`, Open Sea):** French and Russian, search in Settings, page videos in screen recordings and optional SmartScreen on Windows, automatic updates, addresses completed as you type, every ad-block rule on Linux, build attestations, frameless chrome, multi-part Rust downloader & native Downloads popover, open-canvas `kneko://error` with on-demand diagnostics, local `kneko://stats`, native context menus with toolbar hide/restore, public AdBlock list tiers, live 2-column New Tab Mini-Preview, encrypted local vault & smart login popup, in-app uninstaller, Migration v3 with Undo, 10 themes, 4 colour sets with a day and a night version, 8 cats for the window icon + Custom Theme Studio, Vertical Sidebar, Tab Groups, Split View, and `en` / `pt-BR` / `fr` / `ru`.
- **Next:** turning on updates.

## Contributing

Issues and pull requests are welcome. Before opening a PR, run `cargo clippy --all-targets -- -D warnings` and `cargo test`, keep every file of `ui/locales/` in exact key parity with `en.json`, follow [`design.md`](design.md), and keep idle CPU/RAM near zero.

## License

Released under the [MIT License](LICENSE), except for the pictures in `assets/looks`: they are fan art, and the characters and artwork behind them belong to their creators. Kneko is based on [Gunwale](https://github.com/Hansolox80/gunwale), also MIT, whose copyright line stays in that file. A few libraries and the public-suffix data are under the Mozilla Public License 2.0, and the driver interface of `linux_egl.c` comes from libglvnd: see [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
