<p align="center">
  <img src="icon.png" alt="BeaconWeb Icon" width="110" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="lquid8-logo.png" alt="LQUID8 Logo" width="110" />
</p>

<h1 align="center">BeaconWeb</h1>

<p align="center">
  <strong>A lightweight, production-ready Linux desktop wrapper for WhatsApp Web</strong><br />
  Built with Tauri v2 &amp; Rust by <a href="https://github.com/LQUID8">LQUID8</a>
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-00a884.svg" alt="License: MIT" /></a>
  <img src="https://img.shields.io/badge/Platform-Linux%20(x86__64)-38bdf8.svg" alt="Platform: Linux" />
  <img src="https://img.shields.io/badge/Built%20with-Tauri%20v2%20%2B%20Rust-f97316.svg" alt="Built with Tauri v2 and Rust" />
</p>

---

## What BeaconWeb Can Do

BeaconWeb wraps [WhatsApp Web](https://web.whatsapp.com) in a fast, low-memory native Linux shell powered by **Tauri v2** and **WebKitGTK 4.1** — no heavy bundled Chromium or Electron runtime.

### Core Capabilities
- **Persistent Login Across Reboots:** Stores WebKitGTK cookies, LocalStorage, and IndexedDB in a dedicated per-app data directory (`~/.local/share/io.github.lquid8.beaconweb`), so you stay logged in across app restarts and system reboots.
- **Wayland & GPU Stability:** Automatically sets `WEBKIT_DISABLE_DMABUF_RENDERER=1` at startup to prevent Wayland/GPU white-screen issues on Linux.
- **Single Instance Enforcement:** Launching BeaconWeb when it is already running (even when minimized to the system tray) restores and focuses the existing window instead of opening duplicates.
- **Window State Memory:** Remembers your window size, position, and monitor placement across restarts.
- **Proper Linux Dock Integration:** Uses reverse-DNS identifier `io.github.lquid8.beaconweb` and `StartupWMClass=beaconweb` so GNOME, KDE, and other docks match the running window to the BeaconWeb icon.

### System Tray, Unread Counter & Autostart
- **Minimize to Tray on Close:** Closing the main window hides it cleanly to the Linux system tray so you keep receiving notifications in the background.
- **Live Unread Count:** Watches WhatsApp Web for unread messages `(N)` and updates both the system tray tooltip (`BeaconWeb — N unread messages`) and window title (`(N) BeaconWeb`).
- **Start on Login Toggle:** Checkable **Start on Login** menu item automatically creates or removes `~/.config/autostart/io.github.lquid8.beaconweb.desktop`.
- **Built-in About Dialog:** Displays the LQUID8 logo, app version, developer link (`https://github.com/LQUID8`), and disclaimer.

### Seamless Messaging, Reliability & Downloads
- **Auto-Approved Permissions (WhatsApp Web only):** Automatically approves desktop notifications, microphone access (voice notes), and clipboard read/write (pasting screenshots) for `web.whatsapp.com`.
- **Native Spellchecking:** Enables WebKitGTK spellchecking out of the box.
- **Crash & Offline Recovery:** Automatically reloads `https://web.whatsapp.com` if the WebKit web renderer process terminates unexpectedly, or if the network comes back online while WhatsApp Web is stuck on an offline/error screen.
- **Direct Downloads to `~/Downloads`:** Files downloaded from WhatsApp Web save directly into your Linux `~/Downloads` directory without silently overwriting existing files.
- **Safe External Link Handling:** Links to `whatsapp.com` and `whatsapp.net` stay inside BeaconWeb; all other external links open safely in your default Linux browser.

---

## System Tray & Shortcuts

| Action | How |
| --- | --- |
| **Open / Focus BeaconWeb** | Left-click the tray icon or select **Open BeaconWeb** from the tray menu |
| **Reload WhatsApp Web** | Press `Ctrl+R`, `F5`, or select **Reload** from the tray menu |
| **Start on Login** | Toggle **Start on Login** in the tray menu |
| **About BeaconWeb** | Select **About BeaconWeb** in the tray menu |
| **Quit Completely** | Select **Quit** in the tray menu (clicking the window `X` hides to tray) |

---

Clone the repository
Open your terminal and download the project to your computer:

Bash
git clone https://github.com/LQUID8/BeaconWeb.git
cd BeaconWeb
(If the repository is private, ensure you have configured GitHub SSH keys or a Personal Access Token, or download the source code directly via the green Code → Download ZIP button on the GitHub page.)

2. Check the project files and install dependencies
List the files in the folder (ls on macOS/Linux or dir on Windows) and run the setup command that matches the files inside:

If there is a README.md file: Open it to check for custom environment variables (.env files), database setups, or specific build flags.

Node.js / JavaScript / TypeScript (contains package.json):

Bash
npm install
npm run dev   # or: npm start
Python (contains requirements.txt or pyproject.toml):

Bash
python -m venv venv
source venv/bin/activate   # On Windows: venv\Scripts\activate
pip install -r requirements.txt
Docker (contains Dockerfile or docker-compose.yml):

Bash
docker compose up --build
Elixir / Phoenix (contains mix.exs):

Bash
mix deps.get
mix phx.server
.NET / C# (contains .csproj or .sln):

Bash
dotnet restore
dotnet run

## Installing on Linux

Download the latest release from the [GitHub Releases](https://github.com/LQUID8/BeaconWeb/releases) page (or use the packages in `dist/`):

### Option 1: Universal `.AppImage` (Any Linux Distro)
Works on Ubuntu, Debian, Fedora, Arch, Linux Mint, Pop!\_OS, openSUSE, and more:

```bash
chmod +x BeaconWeb_*.AppImage
./BeaconWeb_*.AppImage
```

> **Note:** On Ubuntu 22.04+, if AppImages do not launch immediately, install FUSE 2: `sudo apt install libfuse2`.

### Option 2: `.deb` Package (Ubuntu / Debian / Mint / Pop!\_OS)

```bash
sudo apt install ./BeaconWeb_*.deb
```

Then launch **BeaconWeb** from your application launcher or run `beaconweb` from a terminal.

---

## Building from Source

### 1. Install Linux System Dependencies

**Ubuntu / Debian / Linux Mint / Pop!\_OS:**
```bash
sudo apt update && sudo apt install -y \
  build-essential curl wget file patchelf pkg-config \
  libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev \
  librsvg2-dev libssl-dev libxdo-dev libsoup-3.0-dev \
  libjavascriptcoregtk-4.1-dev
```

**Fedora:**
```bash
sudo dnf install -y \
  webkit2gtk4.1-devel gtk3-devel libappindicator-gtk3-devel \
  librsvg2-devel openssl-devel libxdo-devel patchelf file
```

**Arch Linux / Manjaro:**
```bash
sudo pacman -S --needed \
  webkit2gtk-4.1 gtk3 libayatana-appindicator \
  librsvg openssl xdotool patchelf base-devel
```

### 2. Install Rust & Tauri v2 CLI

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"
cargo install tauri-cli --version "^2" --locked
```

### 3. Generate Icons, Test & Build

```bash
git clone https://github.com/LQUID8/BeaconWeb.git
cd BeaconWeb

# Generate all icon sizes from icon.png
cargo tauri icon icon.png

# Run Rust unit tests
(cd src-tauri && cargo test)

# Build production .deb and .AppImage bundles
cargo tauri build --bundles deb,appimage
```

Built packages are output to:
- `src-tauri/target/release/bundle/deb/` (`.deb`)
- `src-tauri/target/release/bundle/appimage/` (`.AppImage`)

### Running in Development Mode

```bash
cargo tauri dev
```

---

## Automated GitHub Releases (CI/CD)

This repository includes [`.github/workflows/release.yml`](.github/workflows/release.yml), which automatically tests and builds `.deb` and `.AppImage` packages on Ubuntu 22.04 whenever a version tag matching `v*` is pushed:

```bash
git tag v0.1.0
git push origin v0.1.0
```

Artifacts are automatically attached to the corresponding GitHub Release.

---

## Privacy & Data Storage

- BeaconWeb does not collect telemetry, analytics, or credentials.
- All WhatsApp Web session data stays locally on your machine in `~/.local/share/io.github.lquid8.beaconweb`.
- Window size/position state is stored in `~/.local/share/io.github.lquid8.beaconweb` / `~/.config/io.github.lquid8.beaconweb`.
- Autostart entry (when enabled) is stored at `~/.config/autostart/io.github.lquid8.beaconweb.desktop`.

---

## Disclaimer

**BeaconWeb is an independent, unofficial open-source wrapper for WhatsApp Web.**  
It is not affiliated with, endorsed by, sponsored by, or officially connected to WhatsApp LLC or Meta Platforms, Inc. "WhatsApp" and the WhatsApp logo are registered trademarks of Meta Platforms, Inc.

---

## License

MIT License — Copyright &copy; 2026 [LQUID8](https://github.com/LQUID8). See [LICENSE](LICENSE) for details.
