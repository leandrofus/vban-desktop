import { ChevronDown, ChevronUp, Radar, Trash2 } from "lucide-react";
import type { Translations } from "../i18n";
import type { Device, FoundDevice, SendConfig, StreamStatus } from "../types";
import { ToggleSwitch } from "./ToggleSwitch";
import { VuMeter } from "./VuMeter";

interface SendStripProps {
  stream: SendConfig;
  status?: StreamStatus;
  devices: Device[];
  platform: string;
  sampleRates: number[];
  sampleFormats: string[];
  maxChannels: number;
  expanded: boolean;
  searching: boolean;
  foundDevices: FoundDevice[];
  t: Translations;
  onToggleExpand: () => void;
  onToggleEnabled: (enabled: boolean) => void;
  onChange: (next: SendConfig) => void;
  onRemove: () => void;
  onSearch: () => void;
}

function captureLabel(capture: string, devices: Device[], platform: string, t: Translations): string {
  if (!capture) {
    return platform === "windows" ? t.defaultOutputLoopback : t.virtualOutputVban;
  }
  const [prefix, name] = capture.split(/:(.+)/);
  const dev = devices.find((d) => d.name === name);
  const label = dev ? dev.description : name;
  return prefix === "source" ? t.micShort(label) : t.monitorShort(label);
}

export function SendStrip({
  stream,
  status,
  devices,
  platform,
  sampleRates,
  sampleFormats,
  maxChannels,
  expanded,
  searching,
  foundDevices,
  t,
  onToggleExpand,
  onToggleEnabled,
  onChange,
  onRemove,
  onSearch,
}: SendStripProps) {
  const badge = !stream.enabled
    ? { text: t.badgeOff, cls: "off" }
    : status?.active && status.level > 0.0001
      ? { text: t.badgeOnAir, cls: "live" }
      : status?.active
        ? { text: t.badgeSilence, cls: "silence" }
        : { text: t.badgeWait, cls: "" };

  const captureOptions = [
    {
      value: "",
      label: platform === "windows" ? t.whatPlaysDefault : t.virtualOutputHint,
    },
    ...devices.map((d) => ({
      value: `${d.kind === "Output" ? "monitor" : "source"}:${d.name}`,
      label: d.kind === "Output" ? t.whatPlaysOn(d.description) : t.microphone(d.description),
    })),
  ];

  const hasCapture = captureOptions.some((o) => o.value === stream.capture);

  return (
    <article className={`strip${stream.enabled ? "" : " strip-disabled"}`}>
      <div className="strip-head">
        <ToggleSwitch
          checked={stream.enabled}
          onChange={onToggleEnabled}
          label={t.enableSend(stream.stream)}
          t={t}
        />
        <div className="strip-ident">
          <div className="strip-title-row">
            <span className="strip-name">{stream.stream || t.unnamed}</span>
            <span className={`state-badge ${badge.cls}`}>{badge.text}</span>
          </div>
          <div className="strip-route mono">
            {captureLabel(stream.capture, devices, platform, t)} → {stream.to || t.noDestination}
          </div>
        </div>
        <div className="strip-controls">
          <button
            type="button"
            className="btn btn-ghost btn-icon"
            onClick={onToggleExpand}
            aria-label={expanded ? t.hideSettings : t.editSend}
            title={t.streamSettings}
          >
            {expanded ? <ChevronUp size={16} /> : <ChevronDown size={16} />}
          </button>
          <button
            type="button"
            className="btn btn-danger-ghost btn-icon"
            onClick={onRemove}
            aria-label={t.removeSend(stream.stream)}
            title={t.removeSendTitle}
          >
            <Trash2 size={15} />
          </button>
        </div>
      </div>

      <VuMeter status={status} enabled={stream.enabled} kind="send" t={t} />

      {expanded && (
        <div className="strip-drawer">
          <div className="field-grid">
            <label className="field">
              <span className="field-label">{t.streamNameMax}</span>
              <input
                type="text"
                maxLength={16}
                className="jack-input mono"
                value={stream.stream}
                onChange={(e) => onChange({ ...stream, stream: e.target.value })}
              />
            </label>

            <div className="field">
              <span className="field-label">{t.destinationHost}</span>
              <div className="input-row">
                <input
                  type="text"
                  className="jack-input mono"
                  placeholder="192.168.1.20"
                  value={stream.to}
                  onChange={(e) => onChange({ ...stream, to: e.target.value })}
                />
                <button
                  type="button"
                  className="btn"
                  disabled={searching}
                  onClick={onSearch}
                  title={t.searchLanTitle}
                >
                  <Radar size={14} />
                  {searching ? "…" : t.search}
                </button>
              </div>
              {foundDevices.length > 0 && (
                <div className="found-chips">
                  {foundDevices.map((d) => (
                    <button
                      key={`${d.ip}-${d.device}`}
                      type="button"
                      className="found-chip mono"
                      onClick={() => onChange({ ...stream, to: d.ip })}
                    >
                      {d.host || d.device} ({d.ip})
                    </button>
                  ))}
                </div>
              )}
            </div>

            <label className="field field-full">
              <span className="field-label">{t.audioCaptureSource}</span>
              <select
                className="jack-select"
                value={stream.capture}
                onChange={(e) => onChange({ ...stream, capture: e.target.value })}
              >
                {!hasCapture && (
                  <option value={stream.capture}>{t.unavailable(stream.capture)}</option>
                )}
                {captureOptions.map((o) => (
                  <option key={o.value} value={o.value}>
                    {o.label}
                  </option>
                ))}
              </select>
            </label>

            <label className="field">
              <span className="field-label">{t.sampleRate}</span>
              <select
                className="jack-select mono"
                value={stream.rate}
                onChange={(e) => onChange({ ...stream, rate: Number(e.target.value) })}
              >
                {sampleRates.map((r) => (
                  <option key={r} value={r}>
                    {r} Hz
                  </option>
                ))}
              </select>
            </label>

            <div className="field">
              <span className="field-label">{t.channelsAndFormat}</span>
              <div className="input-row">
                <input
                  type="number"
                  min={1}
                  max={maxChannels}
                  className="jack-input mono"
                  value={stream.channels}
                  onChange={(e) =>
                    onChange({
                      ...stream,
                      channels: Math.max(1, Math.min(maxChannels, Number(e.target.value) || 1)),
                    })
                  }
                />
                <select
                  className="jack-select mono"
                  value={stream.format}
                  onChange={(e) => onChange({ ...stream, format: e.target.value })}
                >
                  {sampleFormats.map((f) => (
                    <option key={f} value={f}>
                      {f}
                    </option>
                  ))}
                </select>
              </div>
            </div>
          </div>
        </div>
      )}
    </article>
  );
}
