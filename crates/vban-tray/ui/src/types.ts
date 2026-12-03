export type ReceiveMode = "playback" | "source";

export interface ReceiveConfig {
  stream: string;
  from: string;
  mode: ReceiveMode;
  output: string;
  latency_ms: number;
  enabled: boolean;
}

export interface SendConfig {
  stream: string;
  to: string;
  capture: string;
  rate: number;
  channels: number;
  format: string;
  enabled: boolean;
}

export interface Config {
  name: string;
  bind: string;
  port: number;
  discoverable: boolean;
  language?: string;
  receive: ReceiveConfig[];
  send: SendConfig[];
}

export interface StreamStatus {
  label: string;
  detail: string;
  enabled: boolean;
  active: boolean;
  packets: number;
  lost: number;
  level: number;
}

export interface Incoming {
  stream: string;
  from: string;
  rate: number;
  channels: number;
  accepted: boolean;
}

export type DeviceKind = "Output" | "Input";

export interface Device {
  kind: DeviceKind;
  name: string;
  description: string;
}

export interface Status {
  error: string | null;
  streams: StreamStatus[];
  incoming: Incoming[];
  devices: Device[];
}

export interface FoundDevice {
  ip: string;
  host: string;
  application: string;
  device: string;
}

export interface AppState {
  config: Config;
  config_error: string | null;
  status: Status | null;
  platform: "linux" | "windows" | string;
  hostname: string;
  sample_rates: number[];
  sample_formats: string[];
  max_channels: number;
}
