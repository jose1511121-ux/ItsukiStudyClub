# ItsukiStudyClub — Desktop (unofficial, experimental)

![status: experimental](https://img.shields.io/badge/status-experimental-orange)
![unofficial](https://img.shields.io/badge/official-no-lightgrey)

An **unofficial, experimental** desktop client for [itsukistudyclub.com](https://itsukistudyclub.com/), written in Rust
with [`tao`](https://crates.io/crates/tao) + [`wry`](https://crates.io/crates/wry) (WebView2). It is not Electron: the
executable is about **1 MB** and the installer about **0.9 MB**.

> **This is not an official app.** It is not affiliated with, endorsed by or connected to Itsuki Study Club or its
> creator. It is an experiment: a small native window around the official website. It was built with AI assistance by
> a fan, not by a professional developer. If you are the creator and want it changed, renamed or removed, just ask.

*(Documentación en español: [README.es.md](README.es.md).)*

## What it does

- Opens the official site in a native window with a persistent session (cookies live in the OS WebView2 profile).
- **Does not copy or re-host any content**: the website, sign-in, videos, chat, plans, payments and subscriptions are
  all the official ones. If someone buys a plan, the payment goes directly to the site's Stripe account.
- Single instance: launching it twice focuses the existing window.
- Remembers window size, position, maximized state and zoom between sessions
  (`%LOCALAPPDATA%\ItsukiStudyClub\state.json`).
- External links (anything that is not the site, Stripe, Google or Cloudflare) open in the system browser.
- Popups that belong to the app's own flows (Google sign-in, Stripe Checkout) open inside the app.
- Signs in with a regular Chrome user agent and presents as desktop Chrome where needed, because Google's risk engine
  rejects embedded-browser user agents.
- **Stripe Checkout layout fit**: only on `checkout.stripe.com`, when the window is narrower than 1010 CSS pixels
  (for example a half-screen snapped window), the page zoom is lowered slightly so Stripe keeps its compact
  two-column layout (summary + payment form) instead of switching to the very tall stacked one. The normal zoom comes
  back on the rest of the site, and the manual zoom shortcuts keep working.
- White canvas (like a normal browser) so pages that leave their background transparent, such as Stripe Checkout,
  render cleanly instead of showing a dark window background around white panels.
- Shortcuts: `F5` / `Ctrl+R` reload · `F11` fullscreen · `Esc` leave fullscreen · `Ctrl +` / `Ctrl -` zoom ·
  `Ctrl+0` zoom 100 % · `Ctrl+Q` quit.
- Diagnostics hooks (environment variables): `ITSUKI_DEBUG_PORT=9222` enables WebView2 remote debugging and
  DevTools on that port; `ITSUKI_DATA_DIR=<path>` uses a separate data/profile folder, so a test instance never
  touches a real session.

## Structure

```
itsuki-desktop/
├─ src/main.rs              App code (window, WebView2, shortcuts, state, checkout fit)
├─ build.rs                 Icon and .exe metadata (winres)
├─ assets/
│  ├─ logo-192.png          Official public site icon (itsukistudyclub.com/site/icons/icon-192.png)
│  ├─ icon.ico              Multi-size icon (16–256) generated from logo-192.png
│  ├─ icon_256.rgba         Window icon at runtime
│  ├─ icon-preview-256.png  Icon preview
│  └─ make_icon.ps1         Icon generator
├─ installer/installer.nsi  NSIS script (per-user install, no admin, English wizard)
├─ dist/                    Built executable + installer (not tracked in git)
├─ README.md                This file (English)
├─ README.es.md             Spanish documentation
├─ NOTICE.md                Unofficial / experimental notice
└─ VERSION.txt              Version, changelog and SHA-256 hashes (in release packages)
```

## Build

Requirements: stable Rust (MSVC), Visual Studio C++ Build Tools and the Windows SDK. NSIS 3.x for the installer.

```powershell
cargo build --release
Copy-Item target\release\itsuki-desktop.exe dist\ItsukiStudyClub.exe
```

Installer (NSIS 3.x):

```powershell
cd installer
makensis installer.nsi
```

The installer is a simple English wizard (**Welcome → Install → Finish** with a "Launch Itsuki Study Club now"
checkbox). It installs per user, without administrator rights.

## Install

- Download `ItsukiStudyClub-Setup-1.0.6.exe` from the [Releases page](../../releases) and run it. It is not code-signed,
  so Windows SmartScreen may warn: click "More info" → "Run anyway".
- **Windows 10/11 x64 only.** There is no Linux or macOS build: the app uses WebView2, which is a Windows component.
- Run `ItsukiStudyClub-Setup-<version>.exe`.
- Program: `%LOCALAPPDATA%\Programs\Itsuki Study Club\`
- Shortcuts: Desktop and Start Menu
- Data: `%LOCALAPPDATA%\ItsukiStudyClub\` (cookies / session, window settings, WebView2 cache)
- Uninstall: Settings → Apps, or the "Uninstall Itsuki Study Club" shortcut.

## Where payments go

Every payment is handled by the site's own Stripe Checkout inside the window. Nothing is intercepted, proxied or
re-routed, and the app never sees card data. Money goes to the same Stripe account as when buying on the website.

## Notes and limitations

- The app is a shell: anything that changes on the website (layout, sign-in, bot checks, Stripe's markup) can affect
  it. The checkout zoom fit is a cosmetic workaround based on Stripe's current breakpoint (1000 CSS px).
- Overall memory use while a page is open is similar to a browser tab, because the page is rendered by WebView2
  (already part of Windows 10/11). The Rust host process itself is small (a few MB).
- Windows 10/11 x64 only.
- There is no Android app. Google blocks its sign-in inside embedded browsers, so the experimental Android version was
  removed. On Android, use the official website in Chrome: menu (⋮) → "Add to Home screen" to get an icon like an app.

## Usage notice

This is a personal, non-commercial experiment. The Terms of itsukistudyclub.com prohibit automated scraping and
reselling paid access, so this app must not be published, distributed or sold without the site creator's permission.
All trademarks, content and services belong to their respective owners.

## AI disclosure

Built with AI assistance. It is provided as-is, without warranties of any kind; review the code before running or
sharing it.
