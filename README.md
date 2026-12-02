# VBAN Desktop

Streams de audio [VBAN](https://vb-audio.com/Voicemeeter/vban.htm) para Linux (PipeWire) y Windows (WASAPI), escrito en Rust.

- **Recepción:** suena directo por los altavoces o salida elegida (en Linux también puede crear un micrófono virtual `VBAN <stream> (receive)`; en Windows se puede enviar a un cable virtual como VB-Cable).
- **Envío:** captura lo que suena en una salida (loopback/monitor), un micrófono o, en Linux, una salida virtual `VBAN <stream> (send)`.
- **Internet:** reordenado de paquetes, relleno de pérdidas con silencio, búfer configurable y compensación de deriva de reloj.

## Instalación

Descarga el instalador para tu sistema desde [Releases](https://github.com/leandrofus/vban-desktop/releases):

- **Debian / Ubuntu (`.deb`):** `sudo apt install ./vban-desktop_*_amd64.deb` — habilita e inicia el servicio de usuario `vband.service` automáticamente.
- **Fedora / RHEL (`.rpm`):** `sudo dnf install ./vban-desktop-*.x86_64.rpm` — habilita e inicia `vband.service` automáticamente.
- **Arch Linux (`.pkg.tar.zst`):** `sudo pacman -U ./vban-desktop-*.pkg.tar.zst` — habilita e inicia `vband.service` automáticamente.
- **Windows (`-setup.exe`):** instala `vban-tray.exe` y `vband.exe`, abre el puerto UDP 6980 en el Firewall de Windows, configura el inicio automático en segundo plano y lo deja funcionando en la bandeja del sistema. También hay un `.zip` portable.

### Compilar desde código fuente

Necesita [Rust](https://rustup.rs) 1.95 o posterior (y en Linux, PipeWire en ejecución):

```bash
# Debian / Ubuntu
sudo apt install build-essential pkg-config libclang-dev libpipewire-0.3-dev libxkbcommon-x11-0
# Fedora
sudo dnf install gcc make pkgconf-pkg-config clang-devel pipewire-devel pipewire-utils libxkbcommon-x11

cargo build --release
```

El equipo que recibe debe permitir el puerto UDP 6980 (`sudo ufw allow 6980/udp` o
`sudo firewall-cmd --add-port=6980/udp`).

Para actualizar desde código fuente: `git pull && cargo build --release` y reinicia la aplicación.

## Uso con ventana

```bash
./target/release/vban-tray
```

Abre la ventana y deja un icono en la bandeja. En GNOME el icono necesita la extensión AppIndicator;
sin ella solo se abre la ventana, y al cerrarla se detiene el servicio que ella haya arrancado.

- **Enviar:** elige qué capturar (lo que suena en una salida, un micrófono o la salida virtual VBAN),
  el destino y el nombre del stream.
- **Recibir:** los streams que llegan aparecen en "Llegando ahora"; pulsa "Recibir este" y elige la salida.

El medidor distingue entre no recibir nada, recibir silencio y recibir audio.

## Uso por terminal

```bash
vband &                                  # el servicio
vband devices                            # salidas y micrófonos
vband send mica --to 10.0.0.5 --monitor NOMBRE_DE_SALIDA
vband receive mica --from 10.0.0.2 --output NOMBRE_DE_SALIDA --latency 150
vband status                             # niveles, paquetes y streams entrantes
vband remove send mica
vband discover                           # equipos VBAN en la red local
```

(`vband` está en `./target/release/`.)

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
- `crates/vban-tray`: bandeja y ventana

## Licencia

MIT. Proyecto original en Python por Leandro Fusco.
