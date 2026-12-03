# Architecture

VBAN Desktop is a Rust workspace that implements [VBAN](https://vb-audio.com/Voicemeeter/vban.htm) audio streaming for Linux (PipeWire) and Windows (WASAPI).

## Design Principles

- **Audio isolation:** The audio daemon (`vband`) runs as an independent process from the desktop UI (`vban-tray`). They communicate exclusively through atomically written configuration and status files so a UI crash or restart never interrupts audio.
- **Zero `unsafe` in workspace crates:** The workspace enforces `unsafe_code = "forbid"` in `Cargo.toml`.
- **I/O-free protocol core:** Wire encoding/decoding, packet reordering, and clock-drift compensation live in `vban-proto` with no OS or network dependencies, making them fast to unit-test deterministically.
- **Lock-free real-time audio path:** Audio callbacks exchange samples with network threads through bounded single-producer/single-consumer ring buffers (`rtrb`).

## Workspace Layout

```text
vban-desktop/
├── crates/
│   ├── vban-proto/    # VBAN spec rev 13 wire format, PING0, jitter reorder, drift reader (no I/O)
│   ├── vban-common/   # Shared Config/Status types, atomic file I/O, LAN discovery (PING0)
│   ├── vband/         # Background audio daemon and CLI (PipeWire on Linux, WASAPI on Windows)
│   └── vban-tray/     # Tauri v2 desktop window & system tray + React/Vite UI (crates/vban-tray/ui)
├── packaging/         # Linux (.deb, .rpm, .pkg.tar.zst, systemd) and Windows installer assets
└── site/              # Project landing page built with Astro (GitHub Pages)
```

### `crates/vban-proto`

Pure logic with no system I/O:

- **`lib.rs`**: VBAN header parsing/serialization (28-byte header, up to 1436-byte payload), all 21 VBAN sample rates, PCM sample conversion (`u8`, `i16`, `i24`, `i32`, `f32`, `f64`) to/from normalized `f32`.
- **`jitter.rs`**:
  - `Reorder`: Bounded out-of-order packet buffer with resync on large frame jumps, late-packet accounting, and bounded silence concealment for lost packets.
  - `DriftReader`: Reads interleaved frames from a FIFO while nudging the playback rate by up to ±0.5% so the buffer fill stays near the configured target latency despite sender/receiver clock mismatch.
- **`ping.rs`**: VBAN `PING0` identification request/reply encoding and decoding.

### `crates/vban-common`

Shared contract between `vband` and `vban-tray`:

- **`lib.rs`**: `Config`, `Receive`, `Send`, `ReceiveMode`, `Status`, `StreamStatus`, and `Incoming` structs, platform-specific config/status paths, and `write_atomic` (temp file + rename) to prevent partial reads.
- **`discover.rs`**: UDP broadcast/unicast `PING0` discovery helper used by both `vband discover` and the tray UI.

### `crates/vband`

Single binary serving both as the background daemon (`vband`) and the CLI (`vband devices|send|receive|status|remove|discover`):

- **`main.rs`**: Entry point, CLI dispatch, and Linux session supervisor loop. Watches `config.toml` modification time and cleanly reloads on changes; retries on transient errors (port in use, PipeWire unavailable) and publishes errors to `status.json`.
- **`net.rs`**:
  - Shared UDP socket bound with a 1 MiB receive buffer and DSCP EF (`0xB8`) QoS marking (best-effort).
  - One receiver thread demultiplexes incoming packets by stream name and optional source IP, answers `PING0` when `discoverable = true`, tracks unconfigured incoming streams, runs `Reorder`, and pushes decoded `f32` samples into per-stream `rtrb` ring buffers. When a stream's sample rate or channel count changes, it notifies the audio loop via `FormatSender` (`NewFormat`).
  - One dedicated thread per enabled send stream reads captured audio from its `rtrb` ring buffer, encodes VBAN packets, and periodically re-resolves destination hostnames (every 30 s).
- **`audio.rs` & `devices.rs` (Linux)**: PipeWire integration for enumerating outputs/microphones, creating playback streams or virtual microphones (`VBAN <stream> (receive)`), and capturing monitors, microphones, or virtual outputs (`VBAN <stream> (send)`).
- **`windows.rs` (Windows)**: WASAPI audio backend and Windows daemon loop (playback, loopback capture, microphone capture).
- **`cli.rs`**: Subcommands that inspect `status.json`, enumerate devices, discover LAN peers, or mutate `config.toml`.

### `crates/vban-tray`

Tauri v2 desktop application and system tray:

- **`src/main.rs`**: Manages the tray icon/menu, shows or hides the main window, optionally spawns/stops `vband` when not managed by systemd/service, exposes Tauri commands to read/write `config.toml`, poll `status.json`, list devices, and run LAN discovery.
- **`ui/`**: React + TypeScript + Vite frontend with real-time VU meters, receive/send channel strips, unconfigured incoming stream detection, and EN/ES/RU localization (`src/i18n.ts`).

## Process & Data Flow

```text
               config.toml (atomic write)
  vban-tray / CLI ─────────────────────► vband (daemon)
        ▲                                  │       ▲
        │ status.json (atomic write, ~200ms)       │
        └──────────────────────────────────┘       │
                                                   ▼
                                          ┌─────────────────┐
                                          │   UDP :6980     │
                                          └────────┬────────┘
                         Receive: Reorder ──► rtrb ──► DriftReader ──► PipeWire / WASAPI
                         Send:    UDP TX  ◄── rtrb ◄────────────────── PipeWire / WASAPI
```

## Configuration & Runtime Files

| File | Linux | Windows |
|---|---|---|
| Config | `~/.config/vban-desktop/config.toml` | `%APPDATA%\vban-desktop\config.toml` |
| Status | `$XDG_RUNTIME_DIR/vban-desktop.status.json` (fallback: temp dir) | `%TEMP%\vban-desktop.status.json` |
