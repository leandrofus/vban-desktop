import { ChevronDown, ChevronUp, Trash2 } from "lucide-react";
import type { Translations } from "../i18n";
import type { Device, ReceiveConfig, StreamStatus } from "../types";
import { ToggleSwitch } from "./ToggleSwitch";
import { VuMeter } from "./VuMeter";

interface ReceiveStripProps {
  stream: ReceiveConfig;
  status?: StreamStatus;
  devices: Device[];
  platform: string;
  expanded: boolean;
  t: Translations;
  onToggleExpand: () => void;
  onToggleEnabled: (enabled: boolean) => void;
  onChange: (next: ReceiveConfig) => void;
  onRemove: () => void;
}

function outputLabel(stream: ReceiveConfig, devices: Device[], platform: string, t: Translations): string {
  if (platform !== "windows" && stream.mode === "source") {
    return t.virtualMic;
  }
  if (!stream.output) return t.defaultOutput;
  const dev = devices.find((d) => d.kind === "Output" && d.name === stream.output);
  return dev ? dev.description : stream.output;
}

export function ReceiveStrip({
  stream,
  status,
  devices,
  platform,
  expanded,
  t,
  onToggleExpand,
  onToggleEnabled,
  onChange,
  onRemove,
}: ReceiveStripProps) {
  const badge = !stream.enabled
    ? { text: t.badgeOff, cls: "off" }
    : status?.active && status.level > 0.0001
      ? { text: t.badgeAudio, cls: "live" }
      : status?.active
        ? { text: t.badgeSilence, cls: "silence" }
        : { text: t.badgeWait, cls: "" };

  const outputs = devices.filter((d) => d.kind === "Output");
  const hasOutput = !stream.output || outputs.some((d) => d.name === stream.output);

  return (
    <article className={`strip${stream.enabled ? "" : " strip-disabled"}`}>
      <div className="strip-head">
        <ToggleSwitch
          checked={stream.enabled}
          onChange={onToggleEnabled}
          label={t.enableReceive(stream.stream)}
          t={t}
        />
        <div className="strip-ident">
          <div className="strip-title-row">
            <span className="strip-name">{stream.stream || t.unnamed}</span>
            <span className={`state-badge ${badge.cls}`}>{badge.text}</span>
          </div>
          <div className="strip-route mono">
            {stream.from || t.anyIp} → {outputLabel(stream, devices, platform, t)} · {stream.latency_ms} ms
          </div>
        </div>
        <div className="strip-controls">
          <button
            type="button"
            className="btn btn-ghost btn-icon"
            onClick={onToggleExpand}
            aria-label={expanded ? t.hideSettings : t.editReceive}
            title={t.streamSettings}
          >
            {expanded ? <ChevronUp size={16} /> : <ChevronDown size={16} />}
          </button>
          <button
            type="button"
            className="btn btn-danger-ghost btn-icon"
            onClick={onRemove}
            aria-label={t.removeReceive(stream.stream)}
            title={t.removeReceiveTitle}
          >
            <Trash2 size={15} />
          </button>
        </div>
      </div>

      <VuMeter status={status} enabled={stream.enabled} kind="receive" t={t} />

      {expanded && (
        <div className="strip-drawer">
          <div className="field-grid">
            <label className="field">
              <span className="field-label">{t.streamName}</span>
              <input
                type="text"
                maxLength={16}
                className="jack-input mono"
                value={stream.stream}
                onChange={(e) => onChange({ ...stream, stream: e.target.value })}
              />
            </label>

            <label className="field">
              <span className="field-label">{t.onlyFromIpHost}</span>
              <input
                type="text"
                className="jack-input mono"
                placeholder={t.anyPlaceholder}
                value={stream.from}
                onChange={(e) => onChange({ ...stream, from: e.target.value })}
              />
            </label>

            {platform !== "windows" && (
              <div className="field field-full">
                <span className="field-label">{t.deliverAs}</span>
                <div className="radio-group">
                  <button
                    type="button"
                    className={`radio-pill${stream.mode === "playback" ? " selected" : ""}`}
                    onClick={() => onChange({ ...stream, mode: "playback" })}
                  >
                    {t.soundOnOutput}
                  </button>
                  <button
                    type="button"
                    className={`radio-pill${stream.mode === "source" ? " selected" : ""}`}
                    onClick={() => onChange({ ...stream, mode: "source" })}
                  >
                    {t.virtualMic}
                  </button>
                </div>
              </div>
            )}

            {(platform === "windows" || stream.mode === "playback") && (
              <label className="field field-full">
                <span className="field-label">{t.outputDevice}</span>
                <select
                  className="jack-select"
                  value={stream.output}
                  onChange={(e) => onChange({ ...stream, output: e.target.value })}
                >
                  <option value="">{t.defaultOutput}</option>
                  {!hasOutput && (
                    <option value={stream.output}>{t.unavailable(stream.output)}</option>
                  )}
                  {outputs.map((d) => (
                    <option key={d.name} value={d.name}>
                      {d.description}
                    </option>
                  ))}
                </select>
              </label>
            )}

            <label className="field field-full">
              <span className="field-label">{t.networkBuffer}</span>
              <div className="range-row">
                <input
                  type="range"
                  min={5}
                  max={500}
                  step={5}
                  className="range-input"
                  value={Math.min(500, stream.latency_ms)}
                  onChange={(e) => onChange({ ...stream, latency_ms: Number(e.target.value) })}
                />
                <input
                  type="number"
                  min={5}
                  max={2000}
                  className="jack-input mono"
                  style={{ width: 84 }}
                  value={stream.latency_ms}
                  onChange={(e) =>
                    onChange({
                      ...stream,
                      latency_ms: Math.max(5, Math.min(2000, Number(e.target.value) || 60)),
                    })
                  }
                />
                <span className="mono" style={{ fontSize: 12, color: "var(--ink-2)" }}>
                  ms
                </span>
              </div>
            </label>
          </div>
        </div>
      )}
    </article>
  );
}
