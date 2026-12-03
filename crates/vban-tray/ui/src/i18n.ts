export const LANGS = ["en", "es", "ru"] as const;
export type Lang = (typeof LANGS)[number];

export function detectSystemLang(): Lang {
  const nav = typeof navigator !== "undefined" ? navigator.language?.toLowerCase() : "";
  if (nav?.startsWith("es")) return "es";
  if (nav?.startsWith("ru")) return "ru";
  return "en";
}

export function resolveLang(configured?: string): Lang {
  const norm = configured?.trim().toLowerCase();
  if (norm === "es" || norm === "en" || norm === "ru") return norm;
  return detectSystemLang();
}

export interface Translations {
  loading: string;
  serviceError: string;
  serviceStopped: string;
  audioDirection: string;
  receiveTab: string;
  sendTab: string;
  startService: string;
  generalSettings: string;
  switchLanguageTitle: string;
  nodeSettings: string;
  visibleName: string;
  udpListenPort: string;
  languageLabel: string;
  languageAuto: string;
  discoverableLabel: string;
  searchingLan: string;
  noLanDevices: string;
  foundDevices: (count: number) => string;
  incomingUnconfigured: string;
  receiveNow: string;
  receiveChannels: string;
  addReceive: string;
  noReceiveTitle: string;
  noReceiveDesc: string;
  sendChannels: string;
  addSend: string;
  noSendTitle: string;
  noSendDesc: string;
  unsavedChanges: string;
  discard: string;
  applyChanges: string;
  // Strip shared
  unnamed: string;
  badgeOff: string;
  badgeAudio: string;
  badgeOnAir: string;
  badgeSilence: string;
  badgeWait: string;
  hideSettings: string;
  streamSettings: string;
  disableStream: string;
  enableStream: string;
  unavailable: (name: string) => string;
  // ReceiveStrip
  virtualMic: string;
  defaultOutput: string;
  anyIp: string;
  enableReceive: (stream: string) => string;
  editReceive: string;
  removeReceive: (stream: string) => string;
  removeReceiveTitle: string;
  streamName: string;
  onlyFromIpHost: string;
  anyPlaceholder: string;
  deliverAs: string;
  soundOnOutput: string;
  outputDevice: string;
  networkBuffer: string;
  // SendStrip
  defaultOutputLoopback: string;
  virtualOutputVban: string;
  whatPlaysDefault: string;
  virtualOutputHint: string;
  whatPlaysOn: (desc: string) => string;
  microphone: (desc: string) => string;
  micShort: (desc: string) => string;
  monitorShort: (desc: string) => string;
  noDestination: string;
  enableSend: (stream: string) => string;
  editSend: string;
  removeSend: (stream: string) => string;
  removeSendTitle: string;
  streamNameMax: string;
  destinationHost: string;
  searchLanTitle: string;
  search: string;
  audioCaptureSource: string;
  sampleRate: string;
  channelsAndFormat: string;
  // VuMeter
  levelAria: (db: string) => string;
  disabled: string;
  linked: string;
  waitingSignal: string;
  failedPackets: string;
  lostPackets: string;
  translateDetail: (detail: string) => string;
}

export const translations: Record<Lang, Translations> = {
  en: {
    loading: "Loading VBAN Desktop…",
    serviceError: "Service error",
    serviceStopped: "Service stopped",
    audioDirection: "Audio direction",
    receiveTab: "Receive",
    sendTab: "Send",
    startService: "Start",
    generalSettings: "General settings",
    switchLanguageTitle: "Switch language (EN / ES / RU)",
    nodeSettings: "Node settings",
    visibleName: "Network display name",
    udpListenPort: "UDP listen port",
    languageLabel: "Language",
    languageAuto: "System default",
    discoverableLabel: "Respond to VBAN discovery pings (PING0) on LAN",
    searchingLan: "Searching for VBAN devices on the local network…",
    noLanDevices: "No devices replied on LAN. Over VPN or the internet, type the IP manually.",
    foundDevices: (n) => `Found ${n} VBAN device${n === 1 ? "" : "s"}.`,
    incomingUnconfigured: "Incoming now (unconfigured)",
    receiveNow: "Receive",
    receiveChannels: "Receive channels",
    addReceive: "Add receive",
    noReceiveTitle: "No receive channels configured",
    noReceiveDesc:
      "When another machine sends audio to this UDP port it will appear above for one-click receiving, or add one manually.",
    sendChannels: "Send channels",
    addSend: "Add send",
    noSendTitle: "No send channels configured",
    noSendDesc:
      "Capture what plays on your speakers, a microphone, or a virtual output and stream it over UDP to another machine.",
    unsavedChanges: "You have unapplied changes",
    discard: "Discard",
    applyChanges: "Apply changes",
    unnamed: "Unnamed",
    badgeOff: "OFF",
    badgeAudio: "AUDIO",
    badgeOnAir: "ON AIR",
    badgeSilence: "SILENCE",
    badgeWait: "WAITING",
    hideSettings: "Hide settings",
    streamSettings: "Stream settings",
    disableStream: "Disable stream",
    enableStream: "Enable stream",
    unavailable: (name) => `Unavailable: ${name}`,
    virtualMic: "Virtual microphone",
    defaultOutput: "Default output",
    anyIp: "any IP",
    enableReceive: (s) => `Enable receive ${s}`,
    editReceive: "Edit receive",
    removeReceive: (s) => `Remove receive ${s}`,
    removeReceiveTitle: "Remove receive",
    streamName: "Stream name",
    onlyFromIpHost: "Only from IP / host (empty = anyone)",
    anyPlaceholder: "anyone",
    deliverAs: "Deliver as",
    soundOnOutput: "Sound on an output",
    outputDevice: "Output device",
    networkBuffer: "Network buffer (latency)",
    defaultOutputLoopback: "Default output (loopback)",
    virtualOutputVban: "VBAN virtual output",
    whatPlaysDefault: "What plays (default output)",
    virtualOutputHint: "VBAN virtual output (select it in sound settings)",
    whatPlaysOn: (desc) => `What plays on: ${desc}`,
    microphone: (desc) => `Microphone: ${desc}`,
    micShort: (desc) => `Mic: ${desc}`,
    monitorShort: (desc) => `Monitor: ${desc}`,
    noDestination: "no destination",
    enableSend: (s) => `Enable send ${s}`,
    editSend: "Edit send",
    removeSend: (s) => `Remove send ${s}`,
    removeSendTitle: "Remove send",
    streamNameMax: "Stream name (max 16 ASCII)",
    destinationHost: "Destination (IP or host[:port])",
    searchLanTitle: "Search for VBAN devices on the local network",
    search: "Search",
    audioCaptureSource: "Audio source to capture",
    sampleRate: "Sample rate",
    channelsAndFormat: "Channels & PCM format",
    levelAria: (db) => `Level ${db}`,
    disabled: "Disabled",
    linked: "Linked",
    waitingSignal: "Waiting for signal…",
    failedPackets: "failed",
    lostPackets: "lost",
    translateDetail: (detail) => {
      if (!detail || detail === "waiting" || detail === "disabled") return "";
      return detail
        .replace(" ch, from ", " ch · from ")
        .replace(" ch, to ", " ch · to ");
    },
  },
  es: {
    loading: "Cargando VBAN Desktop…",
    serviceError: "Error en servicio",
    serviceStopped: "Servicio detenido",
    audioDirection: "Dirección de audio",
    receiveTab: "Recibir",
    sendTab: "Enviar",
    startService: "Iniciar",
    generalSettings: "Ajustes generales",
    switchLanguageTitle: "Cambiar idioma (ES / EN / RU)",
    nodeSettings: "Ajustes del nodo",
    visibleName: "Nombre visible en red",
    udpListenPort: "Puerto UDP de escucha",
    languageLabel: "Idioma",
    languageAuto: "Automático (sistema)",
    discoverableLabel: "Responder a búsquedas VBAN (PING0) en la red local",
    searchingLan: "Buscando equipos VBAN en la red local…",
    noLanDevices: "Nadie respondió en LAN. Por VPN o internet escribe la IP manualmente.",
    foundDevices: (n) => `Se encontraron ${n} equipo(s) VBAN.`,
    incomingUnconfigured: "Llegando ahora sin configurar",
    receiveNow: "Recibir",
    receiveChannels: "Canales de recepción",
    addReceive: "Añadir recepción",
    noReceiveTitle: "Sin recepciones configuradas",
    noReceiveDesc:
      "Cuando otro equipo envíe audio a este puerto UDP aparecerá arriba para recibirlo con un clic, o añádelo a mano.",
    sendChannels: "Canales de envío",
    addSend: "Añadir envío",
    noSendTitle: "Sin envíos configurados",
    noSendDesc:
      "Captura lo que suena en tus altavoces, un micrófono o una salida virtual y envíalo por UDP a otro equipo.",
    unsavedChanges: "Hay cambios sin aplicar",
    discard: "Descartar",
    applyChanges: "Aplicar cambios",
    unnamed: "Sin nombre",
    badgeOff: "OFF",
    badgeAudio: "AUDIO",
    badgeOnAir: "AL AIRE",
    badgeSilence: "SILENCIO",
    badgeWait: "ESPERA",
    hideSettings: "Ocultar ajustes",
    streamSettings: "Ajustes del stream",
    disableStream: "Deshabilitar stream",
    enableStream: "Habilitar stream",
    unavailable: (name) => `No disponible: ${name}`,
    virtualMic: "Micrófono virtual",
    defaultOutput: "Salida predeterminada",
    anyIp: "cualquier IP",
    enableReceive: (s) => `Activar recepción ${s}`,
    editReceive: "Editar recepción",
    removeReceive: (s) => `Eliminar recepción ${s}`,
    removeReceiveTitle: "Eliminar recepción",
    streamName: "Nombre del stream",
    onlyFromIpHost: "Solo desde IP / host (vacío = cualquiera)",
    anyPlaceholder: "cualquiera",
    deliverAs: "Entregar como",
    soundOnOutput: "Sonido en una salida",
    outputDevice: "Dispositivo de salida",
    networkBuffer: "Búfer de red (latencia)",
    defaultOutputLoopback: "Salida predeterminada (loopback)",
    virtualOutputVban: "Salida virtual VBAN",
    whatPlaysDefault: "Lo que suena (salida predeterminada)",
    virtualOutputHint: "Salida virtual VBAN (elígela en los ajustes de sonido)",
    whatPlaysOn: (desc) => `Lo que suena en: ${desc}`,
    microphone: (desc) => `Micrófono: ${desc}`,
    micShort: (desc) => `Mic: ${desc}`,
    monitorShort: (desc) => `Monitor: ${desc}`,
    noDestination: "sin destino",
    enableSend: (s) => `Activar envío ${s}`,
    editSend: "Editar envío",
    removeSend: (s) => `Eliminar envío ${s}`,
    removeSendTitle: "Eliminar envío",
    streamNameMax: "Nombre del stream (máx. 16 ASCII)",
    destinationHost: "Destino (IP o host[:puerto])",
    searchLanTitle: "Buscar equipos VBAN en la red local",
    search: "Buscar",
    audioCaptureSource: "Fuente de audio a capturar",
    sampleRate: "Frecuencia",
    channelsAndFormat: "Canales y formato PCM",
    levelAria: (db) => `Nivel ${db}`,
    disabled: "Deshabilitado",
    linked: "Enlazado",
    waitingSignal: "Esperando señal…",
    failedPackets: "fallidos",
    lostPackets: "perdidos",
    translateDetail: (detail) => {
      if (!detail || detail === "waiting" || detail === "disabled") return "";
      return detail
        .replace(" ch, from ", " ch · desde ")
        .replace(" ch, to ", " ch · hacia ")
        .replace("cannot resolve ", "no se resuelve ");
    },
  },
  ru: {
    loading: "Загрузка VBAN Desktop…",
    serviceError: "Ошибка службы",
    serviceStopped: "Служба остановлена",
    audioDirection: "Направление аудио",
    receiveTab: "Приём",
    sendTab: "Отправка",
    startService: "Запустить",
    generalSettings: "Общие настройки",
    switchLanguageTitle: "Сменить язык (RU / EN / ES)",
    nodeSettings: "Настройки узла",
    visibleName: "Отображаемое имя в сети",
    udpListenPort: "UDP-порт прослушивания",
    languageLabel: "Язык",
    languageAuto: "Системный по умолчанию",
    discoverableLabel: "Отвечать на запросы поиска VBAN (PING0) в локальной сети",
    searchingLan: "Поиск устройств VBAN в локальной сети…",
    noLanDevices: "Никто не ответил в локальной сети. Через VPN или интернет введите IP вручную.",
    foundDevices: (n) => `Найдено устройств VBAN: ${n}.`,
    incomingUnconfigured: "Входящие сейчас (не настроены)",
    receiveNow: "Принять",
    receiveChannels: "Каналы приёма",
    addReceive: "Добавить приём",
    noReceiveTitle: "Каналы приёма не настроены",
    noReceiveDesc:
      "Когда другое устройство отправит аудио на этот UDP-порт, поток появится выше для подключения в один клик, или добавьте его вручную.",
    sendChannels: "Каналы отправки",
    addSend: "Добавить отправку",
    noSendTitle: "Каналы отправки не настроены",
    noSendDesc:
      "Захватывайте звук с динамиков, микрофона или виртуального выхода и передавайте его по UDP на другое устройство.",
    unsavedChanges: "Есть неприменённые изменения",
    discard: "Отменить",
    applyChanges: "Применить",
    unnamed: "Без имени",
    badgeOff: "ВЫКЛ",
    badgeAudio: "АУДИО",
    badgeOnAir: "В ЭФИРЕ",
    badgeSilence: "ТИШИНА",
    badgeWait: "ОЖИДАНИЕ",
    hideSettings: "Скрыть настройки",
    streamSettings: "Настройки потока",
    disableStream: "Отключить поток",
    enableStream: "Включить поток",
    unavailable: (name) => `Недоступно: ${name}`,
    virtualMic: "Виртуальный микрофон",
    defaultOutput: "Выход по умолчанию",
    anyIp: "любой IP",
    enableReceive: (s) => `Включить приём ${s}`,
    editReceive: "Изменить приём",
    removeReceive: (s) => `Удалить приём ${s}`,
    removeReceiveTitle: "Удалить приём",
    streamName: "Имя потока",
    onlyFromIpHost: "Только с IP / хоста (пусто = любой)",
    anyPlaceholder: "любой",
    deliverAs: "Выводить как",
    soundOnOutput: "Звук на устройство вывода",
    outputDevice: "Устройство вывода",
    networkBuffer: "Сетевой буфер (задержка)",
    defaultOutputLoopback: "Выход по умолчанию (loopback)",
    virtualOutputVban: "Виртуальный выход VBAN",
    whatPlaysDefault: "Что воспроизводится (выход по умолчанию)",
    virtualOutputHint: "Виртуальный выход VBAN (выберите в настройках звука)",
    whatPlaysOn: (desc) => `Звук с: ${desc}`,
    microphone: (desc) => `Микрофон: ${desc}`,
    micShort: (desc) => `Мик: ${desc}`,
    monitorShort: (desc) => `Монитор: ${desc}`,
    noDestination: "нет адресата",
    enableSend: (s) => `Включить отправку ${s}`,
    editSend: "Изменить отправку",
    removeSend: (s) => `Удалить отправку ${s}`,
    removeSendTitle: "Удалить отправку",
    streamNameMax: "Имя потока (макс. 16 ASCII)",
    destinationHost: "Назначение (IP или хост[:порт])",
    searchLanTitle: "Искать устройства VBAN в локальной сети",
    search: "Найти",
    audioCaptureSource: "Источник захвата аудио",
    sampleRate: "Частота дискретизации",
    channelsAndFormat: "Каналы и формат PCM",
    levelAria: (db) => `Уровень ${db}`,
    disabled: "Отключено",
    linked: "Подключено",
    waitingSignal: "Ожидание сигнала…",
    failedPackets: "ошибок",
    lostPackets: "потеряно",
    translateDetail: (detail) => {
      if (!detail || detail === "waiting" || detail === "disabled") return "";
      return detail
        .replace(" ch, from ", " кан. · от ")
        .replace(" ch, to ", " кан. · к ")
        .replace("cannot resolve ", "не удаётся разрешить ");
    },
  },
};
