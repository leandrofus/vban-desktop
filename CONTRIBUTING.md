# Contributing to VBAN Desktop

Contributions are welcome! Whether you are fixing a bug, improving documentation, adding a translation, or implementing a feature, this guide will help you get started.

## Prerequisites

- **Rust** (stable toolchain, installed via [rustup](https://rustup.rs)) with `clippy` and `rustfmt`
- **Node.js 20+** and `npm` (for the Tauri web UI in `crates/vban-tray/ui` and the Astro site in `site/`)
- **Linux**: a running PipeWire instance and the following system development packages:

  ```bash
  # Debian / Ubuntu
  sudo apt install build-essential pkg-config libclang-dev libpipewire-0.3-dev \
    libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev

  # Fedora
  sudo dnf install gcc make pkgconf-pkg-config clang-devel pipewire-devel pipewire-utils \
    webkit2gtk4.1-devel gtk3-devel libappindicator-gtk3-devel librsvg2-devel
  ```

- **Windows**: MSVC Build Tools (Visual Studio C++ workload) and WebView2 (preinstalled on Windows 10/11).

## Building & Running Locally

1. Build the desktop UI bundle (required before compiling `vban-tray`):

   ```bash
   (cd crates/vban-tray/ui && npm ci && npm run build)
   ```

2. Build the Rust workspace:

   ```bash
   cargo build
   ```

3. Run the daemon or tray app:

   ```bash
   cargo run -p vband
   cargo run -p vban-tray
   ```

For live frontend development on the landing page (`site/`):

```bash
cd site
npm ci
npm run dev
```

## Code Style & Quality Checks

CI runs on both `ubuntu-24.04` and `windows-latest`. Before opening a pull request, make sure these checks pass locally:

```bash
# Format check (uses rustfmt.toml: max_width = 120)
cargo fmt --all -- --check

# Unit tests across all crates
cargo test --workspace

# Clippy with warnings treated as errors
cargo clippy --workspace --all-targets -- -D warnings
```

Keep in mind:

- The workspace sets `unsafe_code = "forbid"` in `Cargo.toml`; do not introduce `unsafe` blocks.
- Keep protocol logic I/O-free inside `crates/vban-proto` and cover new behavior with unit tests.
- See [ARCHITECTURE.md](ARCHITECTURE.md) for an overview of crate boundaries and data flow.

## Translations (i18n)

VBAN Desktop currently ships in English (`en`), Spanish (`es`), and Russian (`ru`). If you add or change user-facing strings, update all supported locales in:

- `crates/vban-tray/ui/src/i18n.ts` (desktop window UI)
- `crates/vban-tray/src/main.rs` (system tray menu)
- `site/src/i18n.ts` (landing page, if applicable)

## Pull Requests & Issues

- **Issues:** Include your OS, audio backend (PipeWire / WASAPI), VBAN Desktop version, and steps to reproduce.
- **Pull requests:** Keep changes focused, explain the motivation in the PR description, and ensure CI passes on Linux and Windows.

## License

By contributing to VBAN Desktop, you agree that your contributions will be licensed under the [MIT License](LICENSE).
