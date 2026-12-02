# VBAN Desktop

Streams de audio [VBAN](https://vb-audio.com/Voicemeeter/vban.htm) como dispositivos virtuales de PipeWire, escrito en Rust. Solo Linux.

- **Recepción:** aparece un micrófono virtual `VBAN <stream> (receive)`, o suena directo por los altavoces.
- **Envío:** aparece una salida virtual `VBAN <stream> (send)`; lo que se reproduzca en ella va a la red.
- **Internet:** reordenado de paquetes, relleno de pérdidas con silencio, búfer configurable y compensación de deriva de reloj.

## Instalación (Debian/Ubuntu)

Necesita PipeWire en ejecución y [Rust](https://rustup.rs) 1.95 o posterior.

```bash
sudo apt install build-essential pkg-config libclang-dev libpipewire-0.3-dev libxkbcommon-x11-0
cargo build --release
```

## Uso

```bash
./target/release/vban-tray          # icono de bandeja; arranca vband si no está en marcha
./target/release/vban-tray config   # solo la ventana de configuración
./target/release/vband              # solo el servicio, sin interfaz
./target/release/vband discover     # lista equipos VBAN de la red local
```

El icono usa StatusNotifierItem. En GNOME hace falta la extensión AppIndicator (Ubuntu la trae activada).

Para actualizar: `git pull && cargo build --release` y reinicia la aplicación.

## Configuración

`~/.config/vban-desktop/config.toml`. El servicio la relee sola al guardarla.

```toml
name = "mi-equipo"
port = 6980

[[receive]]
stream = "Stream1"
from = "192.168.1.20"   # vacío = acepta cualquier origen
mode = "source"         # "source" (micrófono virtual) o "playback" (altavoces)
latency_ms = 60         # en internet, prueba 150-300

[[send]]
stream = "Escritorio"
to = "192.168.1.20:6980"
rate = 48000
channels = 2
format = "i16"          # u8, i16, i24, i32, f32, f64
```

Para enviar audio, elige la salida `VBAN … (send)` en los ajustes de sonido.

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
- `crates/vband`: servicio (red y PipeWire)
- `crates/vban-tray`: bandeja y ventana

## Licencia

MIT. Proyecto original en Python por Leandro Fusco.
