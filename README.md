<p align="center">
  <img src="packaging/linux/vban-desktop.svg" alt="VBAN Desktop" width="96">
</p>

<h1 align="center">VBAN Desktop</h1>

<p align="center">
  <a href="https://github.com/leandrofus/vban-desktop/actions/workflows/ci.yml"><img src="https://github.com/leandrofus/vban-desktop/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/leandrofus/vban-desktop/releases"><img src="https://img.shields.io/github/v/release/leandrofus/vban-desktop" alt="Release"></a>
  <a href="https://github.com/leandrofus/vban-desktop/blob/main/LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT License"></a>
  <a href="https://www.rust-lang.org"><img src="https://img.shields.io/badge/built%20with-Rust-orange" alt="Rust"></a>
</p>

<p align="center">
  <a href="https://vb-audio.com/Voicemeeter/vban.htm">VBAN</a> audio streams for Linux (PipeWire) and Windows (WASAPI), written in Rust.
</p>

<p align="center">
  <a href="https://leandrofus.github.io/vban-desktop/">Website</a> ·
  <a href="https://github.com/leandrofus/vban-desktop/releases">Releases</a> ·
  <a href="#installation">Installation</a> ·
  <a href="#cli-usage">CLI</a> ·
  <a href="#configuration">Configuration</a>
</p>

---

- **Receive:** plays straight through your speakers or chosen output (on Linux it can also create a virtual microphone `VBAN <stream> (receive)`; on Windows you can route it to a virtual cable such as VB-Cable).
- **Send:** captures what is playing on an output (loopback/monitor), a microphone, or, on Linux, a virtual output `VBAN <stream> (send)`.
- **Internet:** packet reordering, silence fill on packet loss, configurable buffer, and clock-drift compensation.

## Installation

You can download any package or installer directly from [Releases](https://github.com/leandrofus/vban-desktop/releases/latest) (including `SHA256SUMS.txt`) or copy the install command for your system from the [website](https://leandrofus.github.io/vban-desktop/#install).

### Linux (`curl`)

```sh
# Debian / Ubuntu (.deb)
curl -fLO https://github.com/leandrofus/vban-desktop/releases/latest/download/vban-desktop_latest_amd64.deb
sudo apt install ./vban-desktop_latest_amd64.deb

# Fedora / RHEL (.rpm)
curl -fLO https://github.com/leandrofus/vban-desktop/releases/latest/download/vban-desktop-latest.x86_64.rpm
sudo dnf install ./vban-desktop-latest.x86_64.rpm

# Arch Linux (.pkg.tar.zst)
curl -fLO https://github.com/leandrofus/vban-desktop/releases/latest/download/vban-desktop-latest-x86_64.pkg.tar.zst
sudo pacman -U ./vban-desktop-latest-x86_64.pkg.tar.zst
```

The packages automatically enable and start the `vband.service` user service and add the system tray launcher.

If you prefer the portable build without installing packages:

```sh
curl -fLO https://github.com/leandrofus/vban-desktop/releases/latest/download/vban-desktop-latest-linux-x86_64.tar.gz
tar -xzf vban-desktop-latest-linux-x86_64.tar.gz
./vban-desktop-*-linux-x86_64/vban-tray
```

The receiving machine must allow UDP port `6980`:

```sh
sudo ufw allow 6980/udp                 # Debian / Ubuntu (UFW)
sudo firewall-cmd --add-port=6980/udp   # Fedora / RHEL (firewalld)
```

### Windows (PowerShell)

Recommended installer (installs `vban-tray.exe` and `vband.exe`, opens UDP port `6980` in Windows Firewall, sets up autostart, and places the app in the system tray):

```powershell
curl.exe -fLO https://github.com/leandrofus/vban-desktop/releases/latest/download/vban-desktop-latest-windows-x86_64-setup.exe
Start-Process -Wait .\vban-desktop-latest-windows-x86_64-setup.exe
```

Portable version (`.zip`):

```powershell
curl.exe -fLO https://github.com/leandrofus/vban-desktop/releases/latest/download/vban-desktop-latest-windows-x86_64.zip
Expand-Archive .\vban-desktop-latest-windows-x86_64.zip -DestinationPath .\vban-desktop
```

### Build from source

Requires stable [Rust](https://rustup.rs), Node.js 20+ (for the web UI in `crates/vban-tray/ui`), and a running PipeWire instance on Linux:

```bash
# Debian / Ubuntu
sudo apt install build-essential pkg-config libclang-dev libpipewire-0.3-dev \
  libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev

# Fedora
sudo dnf install gcc make pkgconf-pkg-config clang-devel pipewire-devel pipewire-utils \
  webkit2gtk4.1-devel gtk3-devel libappindicator-gtk3-devel librsvg2-devel

(cd crates/vban-tray/ui && npm ci && npm run build)
cargo build --release
```

To update from source: run `git pull`, rebuild the UI and `cargo build --release`, and restart the application.

## Desktop app

```bash
vban-tray
```

Opens the window and adds a system tray icon. On GNOME, the tray icon requires the AppIndicator extension;
without it, only the window opens, and closing it stops any daemon instance it started.

- **Send:** choose what to capture (what plays on an output, a microphone, or the virtual VBAN output),
  the destination, and the stream name.
- **Receive:** incoming streams appear under "Incoming now (unconfigured)"; click "Receive" and pick an output.

The level meter distinguishes between no signal, silence, and audio.

## CLI usage

```bash
vband &                                  # background daemon (already running if installed via package)
vband devices                            # outputs and microphones
vband send mica --to 10.0.0.5 --monitor OUTPUT_NAME
vband receive mica --from 10.0.0.2 --output OUTPUT_NAME --latency 150
vband status                             # levels, packets, and incoming streams
vband remove send mica
vband discover                           # VBAN devices on the local network
```

## Configuration

- **Linux:** `~/.config/vban-desktop/config.toml`
- **Windows:** `%APPDATA%\vban-desktop\config.toml`

Managed by both the desktop app and the CLI; the daemon reloads changes automatically.

```toml
name = "my-pc"
port = 6980

[[receive]]
stream = "mica"
from = "192.168.1.20"   # empty = accept from any source
mode = "playback"       # "playback" (speakers/output) or "source" (virtual microphone)
output = ""             # output device name; empty = default
latency_ms = 60         # over the internet, try 150-300

[[send]]
stream = "Desktop"
to = "192.168.1.20:6980"
capture = ""            # empty = virtual output; "monitor:NAME" or "source:NAME"
rate = 48000
channels = 2
format = "i16"          # u8, i16, i24, i32, f32, f64
```

## Over the internet

VBAN has no encryption or authentication. Setting `from` filters by IP address, but IPs can be spoofed.
A VPN (Tailscale, WireGuard) is recommended. Without one, forward the UDP port on the receiver's router.
Hostnames in `from` are resolved when the configuration loads; hostnames in `to` are re-resolved every 30 seconds.

## Compatibility

| VBAN feature | Status |
|---|---|
| PCM audio: 8, 16, 24, 32-bit, float 32 and 64 | Yes |
| All 21 sample rates | Yes (protocol) |
| Channels | Up to 64 |
| Discovery (PING0) | Yes |
| 10- and 12-bit integers | No: the spec does not define their packing |
| VBCA / VBCV codecs | No |
| Serial/MIDI, text, chat, RT-Packet | Not yet |

## Development

`cargo test` · `cargo clippy --all-targets`

- `crates/vban-proto`: protocol, reordering, and drift compensation (no I/O)
- `crates/vban-common`: configuration and status
- `crates/vband`: daemon (networking, PipeWire on Linux, WASAPI on Windows)
- `crates/vban-tray`: system tray and desktop window (Tauri v2)
- `site/`: project landing page in Astro (GitHub Pages)

See [ARCHITECTURE.md](ARCHITECTURE.md) for how the workspace is structured and [CONTRIBUTING.md](CONTRIBUTING.md) for development guidelines.

## License

[MIT](LICENSE).
