export const LANGS = ['es', 'en', 'ru'] as const
export type Lang = (typeof LANGS)[number]

export const langName: Record<Lang, string> = {
  es: 'Español',
  en: 'English',
  ru: 'Русский',
}

export interface Strings {
  title: string
  description: string
  nav: string
  install: string
  usage: string
  releases: string
  issues: string
  latest: string
  headline: string
  lede: string
  ctaInstall: string
  ctaReleases: string
  shipsAsValue: string
  installTitle: string
  installSub: string
  system: string
  copy: string
  copied: string
  directDownload: string
  allReleases: string
  portableLabel: string
  afterLinuxPkg: string
  afterWindows: string
  afterPortable: string
  noRelease: string
  featuresTitle: string
  features: [string, string][]
  modesTitle: string
  modes: [string, string, string][]
  networkTitle: string
  networkLink: string
  networkPoints: string[]
  foot: string
  notFoundTitle: string
  notFoundSub: string
  backHome: string
}

export const strings: Record<Lang, Strings> = {
  es: {
    title: 'VBAN Desktop — Audio VBAN para Linux y Windows',
    description:
      'Streams de audio VBAN de baja latencia para Linux (PipeWire) y Windows (WASAPI), escrito en Rust. Instala con un comando.',
    nav: 'Navegación principal',
    install: 'Instalar',
    usage: 'Uso',
    releases: 'Releases',
    issues: 'Issues',
    latest: 'Última versión',
    headline: 'Audio VBAN nativo para Linux y Windows.',
    lede: 'Envía y recibe audio sin compresión por red local o internet. Dispositivos virtuales en PipeWire, loopback en WASAPI, interfaz en bandeja y servicio en segundo plano escritos en Rust.',
    ctaInstall: 'Instalar ahora',
    ctaReleases: 'Ver releases',
    shipsAsValue: 'Rust sin código unsafe',
    installTitle: 'Instala en segundos',
    installSub: 'Copia el comando para tu sistema o descarga el instalador directamente desde GitHub Releases.',
    system: 'Sistema operativo',
    copy: 'Copiar',
    copied: '¡Copiado!',
    directDownload: 'Descarga directa',
    allReleases: 'Todas las versiones y SHA256SUMS',
    portableLabel: 'Linux (.tar.gz)',
    afterLinuxPkg:
      'El paquete habilita e inicia <code>vband.service</code> automáticamente y añade el icono en la bandeja. Recuerda abrir el puerto UDP <code>6980</code> si recibes desde otra máquina.',
    afterWindows:
      'El instalador instala <code>vban-tray.exe</code> y <code>vband.exe</code>, abre el puerto UDP <code>6980</code> en el Firewall de Windows y configura el inicio automático en bandeja. También hay un <code>.zip</code> portable en Releases.',
    afterPortable:
      'Extrae los binarios <code>vband</code> y <code>vban-tray</code> sin tocar el sistema. Ejecuta <code>vban-tray</code> para abrir la ventana y el servicio.',
    noRelease:
      'Descarga el instalador para tu sistema desde <a href="https://github.com/leandrofus/vban-desktop/releases">GitHub Releases</a>.',
    featuresTitle: 'Todo lo necesario para mover audio por la red',
    features: [
      [
        'Recepción directa o micrófono virtual',
        'Suena directo por tus altavoces o crea un micrófono virtual en Linux (VBAN receive) para usarlo en Discord, OBS o llamadas. En Windows funciona con cualquier salida o VB-Cable.',
      ],
      [
        'Captura cualquier fuente',
        'Envía lo que suena en una salida (loopback/monitor), un micrófono físico o una salida virtual dedicada de PipeWire para rutear apps individuales.',
      ],
      [
        'Preparado para internet',
        'Reordenado de paquetes UDP, relleno de pérdidas con silencio, búfer de latencia configurable y compensación automática de deriva de reloj.',
      ],
      [
        'Ventana y bandeja del sistema',
        'Interfaz oscura estilo rack con medidores VU en tiempo real que distinguen entre sin señal, silencio y audio, más detección automática de streams entrantes.',
      ],
      [
        'Servicio y CLI completa',
        'vband corre en segundo plano como servicio de usuario y recarga config.toml al vuelo. Controla streams, dispositivos y estado desde la terminal.',
      ],
      [
        'Protocolo VBAN fiel',
        'Audio PCM de 8, 16, 24 y 32 bits, float 32 y 64, las 21 frecuencias de muestreo estándar, hasta 64 canales e identificación PING0 en red local.',
      ],
    ],
    modesTitle: 'Control total desde la ventana o la terminal',
    modes: [
      [
        'Enviar audio',
        'Captura la salida del sistema, un micrófono o una salida virtual y envíalo a otro equipo en tu LAN o VPN.',
        'vband send escritorio --to 10.0.0.5 --monitor SALIDA',
      ],
      [
        'Recibir con búfer',
        'Recibe un stream entrante con latencia ajustable (60 ms en LAN, 150–300 ms por internet) hacia tus altavoces.',
        'vband receive mica --from 10.0.0.2 --latency 150',
      ],
      [
        'Descubrir y monitorear',
        'Encuentra equipos VBAN en tu red local con PING0 y revisa niveles, paquetes perdidos y streams activos.',
        'vband discover && vband status',
      ],
    ],
    networkTitle: 'Diseñado para red local e internet',
    networkLink: 'Leer configuración en GitHub',
    networkPoints: [
      'Escrito en Rust con #![forbid(unsafe_code)] en los crates del protocolo y configuración para máxima estabilidad.',
      'Filtra emisores por IP o nombre de host en from; el destino to se resuelve periódicamente cada 30 segundos.',
      'VBAN viaja por UDP 6980 sin cifrado propio: úsalo sobre Tailscale o WireGuard para tráfico seguro por internet.',
      'Archivo único config.toml compartido entre la interfaz gráfica y la CLI, recargado automáticamente sin reiniciar.',
    ],
    foot: 'Licencia MIT · Proyecto original por Leandro Fusco.',
    notFoundTitle: 'Página no encontrada',
    notFoundSub: 'La dirección que buscas no existe o fue movida.',
    backHome: 'Volver al inicio',
  },
  en: {
    title: 'VBAN Desktop — VBAN Audio for Linux & Windows',
    description:
      'Low-latency VBAN audio streaming for Linux (PipeWire) and Windows (WASAPI), written in Rust. Install in one command.',
    nav: 'Main navigation',
    install: 'Install',
    usage: 'Usage',
    releases: 'Releases',
    issues: 'Issues',
    latest: 'Latest release',
    headline: 'Native VBAN audio for Linux and Windows.',
    lede: 'Send and receive uncompressed audio over LAN or the internet. Virtual PipeWire devices, WASAPI loopback, system tray UI, and a background daemon written in Rust.',
    ctaInstall: 'Install now',
    ctaReleases: 'View releases',
    shipsAsValue: 'Rust with zero unsafe',
    installTitle: 'Install in seconds',
    installSub: 'Copy the command for your platform or download the installer directly from GitHub Releases.',
    system: 'Operating system',
    copy: 'Copy',
    copied: 'Copied!',
    directDownload: 'Direct download',
    allReleases: 'All releases & SHA256SUMS',
    portableLabel: 'Linux (.tar.gz)',
    afterLinuxPkg:
      'The package enables and starts <code>vband.service</code> automatically and adds the tray launcher. Open UDP port <code>6980</code> if receiving from another machine.',
    afterWindows:
      'The installer sets up <code>vban-tray.exe</code> and <code>vband.exe</code>, opens UDP port <code>6980</code> in Windows Firewall, and enables tray autostart. A portable <code>.zip</code> is also available in Releases.',
    afterPortable:
      'Extracts the standalone <code>vband</code> and <code>vban-tray</code> binaries without modifying the system. Run <code>vban-tray</code> to launch the window and daemon.',
    noRelease:
      'Download the installer for your platform from <a href="https://github.com/leandrofus/vban-desktop/releases">GitHub Releases</a>.',
    featuresTitle: 'Everything you need to route audio over the network',
    features: [
      [
        'Direct playback or virtual mic',
        'Play straight through your speakers or create a PipeWire virtual microphone on Linux for Discord, OBS, or calls. On Windows, route to any output or VB-Cable.',
      ],
      [
        'Capture any source',
        'Stream desktop audio (loopback/monitor), a physical microphone, or a dedicated PipeWire virtual sink to isolate specific apps.',
      ],
      [
        'Built for the internet',
        'UDP packet reordering, silence concealment on packet loss, configurable jitter buffer, and automatic clock-drift compensation.',
      ],
      [
        'System tray & rack UI',
        'Lightweight dark studio-rack interface with live VU meters distinguishing no signal, silence, and audio, plus automatic incoming stream detection.',
      ],
      [
        'Background daemon & CLI',
        'vband runs quietly as a user service and hot-reloads config.toml. Manage streams, audio devices, and live status from the terminal.',
      ],
      [
        'Full VBAN PCM support',
        '8, 16, 24, and 32-bit integer PCM plus 32/64-bit float, all 21 sample rates, up to 64 channels, and PING0 LAN discovery.',
      ],
    ],
    modesTitle: 'Full control from the window or terminal',
    modes: [
      [
        'Send audio',
        'Capture desktop output, a microphone, or a virtual sink and stream it to another machine on your LAN or VPN.',
        'vband send desktop --to 10.0.0.5 --monitor OUTPUT',
      ],
      [
        'Receive with jitter buffer',
        'Play an incoming stream with tunable latency (60 ms on LAN, 150–300 ms over the internet) on any output.',
        'vband receive mic --from 10.0.0.2 --latency 150',
      ],
      [
        'Discover & monitor',
        'Find VBAN peers on your local network via PING0 and inspect live audio levels, packet counts, and active streams.',
        'vband discover && vband status',
      ],
    ],
    networkTitle: 'Built for LAN and the open internet',
    networkLink: 'Read configuration on GitHub',
    networkPoints: [
      'Written in Rust with #![forbid(unsafe_code)] across the workspace for rock-solid reliability.',
      'Filter senders by IP or hostname in from; target hostnames in to are re-resolved automatically every 30 seconds.',
      'VBAN uses unencrypted UDP 6980: pair it with Tailscale or WireGuard for encrypted internet streaming.',
      'Single config.toml shared between the desktop UI and CLI, automatically reloaded on every change.',
    ],
    foot: 'MIT License · Original project by Leandro Fusco.',
    notFoundTitle: 'Page not found',
    notFoundSub: 'The address you requested does not exist or has moved.',
    backHome: 'Back to home',
  },
  ru: {
    title: 'VBAN Desktop — VBAN-аудио для Linux и Windows',
    description:
      'Потоковая передача аудио VBAN с низкой задержкой для Linux (PipeWire) и Windows (WASAPI), написанная на Rust. Установка одной командой.',
    nav: 'Основная навигация',
    install: 'Установка',
    usage: 'Использование',
    releases: 'Релизы',
    issues: 'Issues',
    latest: 'Последняя версия',
    headline: 'Нативный VBAN-звук для Linux и Windows.',
    lede: 'Передавайте и принимайте несжатое аудио по локальной сети или интернету. Виртуальные устройства PipeWire, захват WASAPI, интерфейс в трее и фоновая служба на Rust.',
    ctaInstall: 'Установить',
    ctaReleases: 'Все релизы',
    shipsAsValue: 'Rust без unsafe-кода',
    installTitle: 'Установка за секунды',
    installSub: 'Скопируйте команду для вашей системы или скачайте установщик напрямую из GitHub Releases.',
    system: 'Операционная система',
    copy: 'Копировать',
    copied: 'Скопировано!',
    directDownload: 'Прямая загрузка',
    allReleases: 'Все релизы и SHA256SUMS',
    portableLabel: 'Linux (.tar.gz)',
    afterLinuxPkg:
      'Пакет автоматически включает и запускает службу <code>vband.service</code> и добавляет значок в трей. Откройте UDP-порт <code>6980</code>, если принимаете звук с другой машины.',
    afterWindows:
      'Установщик ставит <code>vban-tray.exe</code> и <code>vband.exe</code>, открывает UDP-порт <code>6980</code> в брандмауэре Windows и включает автозапуск в трее. В релизах также доступен портативный <code>.zip</code>.',
    afterPortable:
      'Распаковывает автономные бинарники <code>vband</code> и <code>vban-tray</code> без изменений в системе. Запустите <code>vban-tray</code>, чтобы открыть окно и службу.',
    noRelease:
      'Скачайте установщик для вашей системы из <a href="https://github.com/leandrofus/vban-desktop/releases">GitHub Releases</a>.',
    featuresTitle: 'Всё необходимое для передачи аудио по сети',
    features: [
      [
        'Прямой вывод или виртуальный микрофон',
        'Воспроизводите звук напрямую через динамики или создайте виртуальный микрофон в PipeWire для Discord, OBS и звонков. В Windows работает с любым выходом и VB-Cable.',
      ],
      [
        'Захват любого источника',
        'Отправляйте звук системы (loopback/monitor), физический микрофон или выделенный виртуальный выход PipeWire для маршрутизации отдельных приложений.',
      ],
      [
        'Готово к работе через интернет',
        'Восстановление порядка UDP-пакетов, заполнение потерь тишиной, настраиваемый буфер задержки и автоматическая компенсация дрейфа тактовой частоты.',
      ],
      [
        'Окно и значок в трее',
        'Лёгкий тёмный интерфейс с живыми VU-индикаторами (нет сигнала, тишина, аудио) и автоматическим обнаружением входящих потоков.',
      ],
      [
        'Фоновая служба и CLI',
        'vband работает в фоне как пользовательская служба и сам перечитывает config.toml. Управляйте потоками, устройствами и состоянием из терминала.',
      ],
      [
        'Полная поддержка PCM в VBAN',
        '8-, 16-, 24- и 32-битный PCM, float 32 и 64 бит, все 21 частоты дискретизации, до 64 каналов и поиск устройств PING0 в локальной сети.',
      ],
    ],
    modesTitle: 'Полный контроль из окна или терминала',
    modes: [
      [
        'Отправка аудио',
        'Захватите системный вывод, микрофон или виртуальный выход и отправьте поток на другой компьютер в LAN или VPN.',
        'vband send desktop --to 10.0.0.5 --monitor OUTPUT',
      ],
      [
        'Приём с буфером',
        'Принимайте входящий поток с настраиваемой задержкой (60 мс в LAN, 150–300 мс через интернет) на любой выход.',
        'vband receive mic --from 10.0.0.2 --latency 150',
      ],
      [
        'Поиск и мониторинг',
        'Находите VBAN-узлы в локальной сети через PING0 и просматривайте уровни сигнала, потери пакетов и активные потоки.',
        'vband discover && vband status',
      ],
    ],
    networkTitle: 'Для локальной сети и интернета',
    networkLink: 'Настройка на GitHub',
    networkPoints: [
      'Написано на Rust с #![forbid(unsafe_code)] во всём рабочем пространстве для максимальной надёжности.',
      'Фильтрация отправителей по IP или имени хоста в from; адресат to автоматически переразрешается каждые 30 секунд.',
      'VBAN передаётся по UDP 6980 без встроенного шифрования: используйте Tailscale или WireGuard для безопасной передачи через интернет.',
      'Единый файл config.toml для графического интерфейса и CLI с автоматической перезагрузкой при каждом изменении.',
    ],
    foot: 'Лицензия MIT · Оригинальный проект Леандро Фуско.',
    notFoundTitle: 'Страница не найдена',
    notFoundSub: 'Запрошенный адрес не существует или был перемещён.',
    backHome: 'На главную',
  },
}
