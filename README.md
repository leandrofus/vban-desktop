<p align="center">
  <img src="packaging/linux/vban-desktop.svg" alt="VBAN Desktop" width="96">
</p>

<h1 align="center">VBAN Desktop</h1>

<p align="center">
  <a href="https://github.com/leandrofus/vban-desktop/actions/workflows/ci.yml"><img src="https://github.com/leandrofus/vban-desktop/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/leandrofus/vban-desktop/releases"><img src="https://img.shields.io/github/v/release/leandrofus/vban-desktop" alt="Versión"></a>
  <a href="https://github.com/leandrofus/vban-desktop/blob/main/Cargo.toml"><img src="https://img.shields.io/badge/license-MIT-blue" alt="Licencia MIT"></a>
  <a href="https://www.rust-lang.org"><img src="https://img.shields.io/badge/built%20with-Rust-orange" alt="Rust"></a>
</p>

<p align="center">
  Streams de audio <a href="https://vb-audio.com/Voicemeeter/vban.htm">VBAN</a> para Linux (PipeWire) y Windows (WASAPI), escrito en Rust.
</p>

<p align="center">
  <a href="https://leandrofus.github.io/vban-desktop/">Sitio web</a> ·
  <a href="https://github.com/leandrofus/vban-desktop/releases">Releases</a> ·
  <a href="#instalación">Instalación</a> ·
  <a href="#uso-por-terminal">CLI</a> ·
  <a href="#configuración">Configuración</a>
</p>

---

- **Recepción:** suena directo por los altavoces o salida elegida (en Linux también puede crear un micrófono virtual `VBAN <stream> (receive)`; en Windows se puede enviar a un cable virtual como VB-Cable).
- **Envío:** captura lo que suena en una salida (loopback/monitor), un micrófono o, en Linux, una salida virtual `VBAN <stream> (send)`.
- **Internet:** reordenado de paquetes, relleno de pérdidas con silencio, búfer configurable y compensación de deriva de reloj.

## Instalación

Puedes descargar cualquier paquete o instalador directamente desde [Releases](https://github.com/leandrofus/vban-desktop/releases/latest) (con `SHA256SUMS.txt` incluido) o copiar el comando para tu sistema desde el [sitio web](https://leandrofus.github.io/vban-desktop/#install).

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

Los paquetes habilitan e inician el servicio de usuario `vband.service` automáticamente y añaden el lanzador en la bandeja del sistema.

Si prefieres la versión portable sin instalar paquetes:

```sh
curl -fLO https://github.com/leandrofus/vban-desktop/releases/latest/download/vban-desktop-latest-linux-x86_64.tar.gz
tar -xzf vban-desktop-latest-linux-x86_64.tar.gz
./vban-desktop-*-linux-x86_64/vban-tray
```

El equipo que recibe debe permitir el puerto UDP `6980`:

```sh
sudo ufw allow 6980/udp                 # Debian / Ubuntu (UFW)
sudo firewall-cmd --add-port=6980/udp   # Fedora / RHEL (firewalld)
```

### Windows (PowerShell)

Instalador recomendado (instala `vban-tray.exe` y `vband.exe`, abre el puerto UDP `6980` en el Firewall de Windows, configura el inicio automático y lo deja en la bandeja del sistema):

```powershell
curl.exe -fLO https://github.com/leandrofus/vban-desktop/releases/latest/download/vban-desktop-latest-windows-x86_64-setup.exe
Start-Process -Wait .\vban-desktop-latest-windows-x86_64-setup.exe
```

Versión portable (`.zip`):

```powershell
curl.exe -fLO https://github.com/leandrofus/vban-desktop/releases/latest/download/vban-desktop-latest-windows-x86_64.zip
Expand-Archive .\vban-desktop-latest-windows-x86_64.zip -DestinationPath .\vban-desktop
```

### Compilar desde código fuente

Necesita [Rust](https://rustup.rs) estable, Node.js 20+ (para la interfaz web en `crates/vban-tray/ui`) y, en Linux, PipeWire en ejecución:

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

Para actualizar desde código fuente: `git pull`, recompila la UI y `cargo build --release`, y reinicia la aplicación.

## Uso con ventana

```bash
vban-tray
```

Abre la ventana y deja un icono en la bandeja. En GNOME el icono necesita la extensión AppIndicator;
sin ella solo se abre la ventana, y al cerrarla se detiene el servicio que ella haya arrancado.

- **Enviar:** elige qué capturar (lo que suena en una salida, un micrófono o la salida virtual VBAN),
  el destino y el nombre del stream.
- **Recibir:** los streams que llegan aparecen en "Llegando ahora"; pulsa "Recibir este" y elige la salida.

El medidor distingue entre no recibir nada, recibir silencio y recibir audio.

## Uso por terminal

```bash
vband &                                  # el servicio (ya activo si instalaste el paquete)
vband devices                            # salidas y micrófonos
vband send mica --to 10.0.0.5 --monitor NOMBRE_DE_SALIDA
vband receive mica --from 10.0.0.2 --output NOMBRE_DE_SALIDA --latency 150
vband status                             # niveles, paquetes y streams entrantes
vband remove send mica
vband discover                           # equipos VBAN en la red local
```

## Configuración

- **Linux:** `~/.config/vban-desktop/config.toml`
- **Windows:** `%APPDATA%\vban-desktop\config.toml`

La escriben la ventana y los comandos; el servicio la relee sola.

```toml
name = "mi-equipo"
port = 6980

[[receive]]
stream = "mica"
from = "192.168.1.20"   # vacío = acepta cualquier origen
mode = "playback"       # "playback" (sonido) o "source" (micrófono virtual)
output = ""             # nombre de la salida; vacío = predeterminada
latency_ms = 60         # en internet, prueba 150-300

[[send]]
stream = "Escritorio"
to = "192.168.1.20:6980"
capture = ""            # vacío = salida virtual; "monitor:NOMBRE" o "source:NOMBRE"
rate = 48000
channels = 2
format = "i16"          # u8, i16, i24, i32, f32, f64
```

## Por internet

VBAN no tiene cifrado ni autenticación. Rellenar `from` filtra por IP, pero una IP se puede falsificar.
Lo recomendable es una VPN (Tailscale, WireGuard). Sin ella hay que redirigir el puerto UDP en el router del receptor.
El nombre puesto en `from` se resuelve al cargar la configuración; el de `to`, cada 30 segundos.

## Compatibilidad

| Parte de VBAN | Estado |
|---|---|
| Audio PCM: 8, 16, 24, 32 bits, float 32 y 64 | Sí |
| Las 21 frecuencias de muestreo | Sí (el protocolo) |
| Canales | Hasta 64 |
| Identificación (PING0) | Sí |
| Enteros de 10 y 12 bits | No: la especificación no define su empaquetado |
| Códecs VBCA / VBCV | No |
| Serial/MIDI, texto, chat, RT-Packet | Todavía no |

## Desarrollo

`cargo test` · `cargo clippy --all-targets`

- `crates/vban-proto`: protocolo, reordenado y deriva (sin E/S)
- `crates/vban-common`: configuración y estado
- `crates/vband`: servicio (red, PipeWire en Linux y WASAPI en Windows)
- `crates/vban-tray`: bandeja y ventana (Tauri v2)
- `site/`: página del proyecto en Astro (GitHub Pages)

## Licencia

MIT. Proyecto original en Python por Leandro Fusco.
