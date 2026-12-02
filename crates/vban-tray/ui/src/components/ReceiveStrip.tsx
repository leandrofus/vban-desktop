import { ChevronDown, ChevronUp, Trash2 } from "lucide-react";
import type { Device, ReceiveConfig, StreamStatus } from "../types";
import { ToggleSwitch } from "./ToggleSwitch";
import { VuMeter } from "./VuMeter";

interface ReceiveStripProps {
  stream: ReceiveConfig;
  status?: StreamStatus;
  devices: Device[];
  platform: string;
  expanded: boolean;
  onToggleExpand: () => void;
  onToggleEnabled: (enabled: boolean) => void;
  onChange: (next: ReceiveConfig) => void;
  onRemove: () => void;
}

function outputLabel(stream: ReceiveConfig, devices: Device[], platform: string): string {
  if (platform !== "windows" && stream.mode === "source") {
    return "Micrófono virtual";
  }
  if (!stream.output) return "Salida predeterminada";
  const dev = devices.find((d) => d.kind === "Output" && d.name === stream.output);
  return dev ? dev.description : stream.output;
}

export function ReceiveStrip({
  stream,
  status,
  devices,
  platform,
  expanded,
  onToggleExpand,
  onToggleEnabled,
  onChange,
  onRemove,
}: ReceiveStripProps) {
  const badge = !stream.enabled
    ? { text: "OFF", cls: "off" }
    : status?.active && status.level > 0.0001
      ? { text: "AUDIO", cls: "live" }
      : status?.active
        ? { text: "SILENCIO", cls: "silence" }
        : { text: "ESPERA", cls: "" };

  const outputs = devices.filter((d) => d.kind === "Output");
  const hasOutput = !stream.output || outputs.some((d) => d.name === stream.output);

  return (
    <article className={`strip${stream.enabled ? "" : " strip-disabled"}`}>
      <div className="strip-head">
        <ToggleSwitch
          checked={stream.enabled}
          onChange={onToggleEnabled}
          label={`Activar recepción ${stream.stream}`}
        />
        <div className="strip-ident">
          <div className="strip-title-row">
            <span className="strip-name">{stream.stream || "Sin nombre"}</span>
            <span className={`state-badge ${badge.cls}`}>{badge.text}</span>
          </div>
          <div className="strip-route mono">
            {stream.from || "cualquier IP"} → {outputLabel(stream, devices, platform)} · {stream.latency_ms} ms
          </div>
        </div>
        <div className="strip-controls">
          <button
            type="button"
            className="btn btn-ghost btn-icon"
            onClick={onToggleExpand}
            aria-label={expanded ? "Ocultar ajustes" : "Editar recepción"}
            title="Ajustes del stream"
          >
            {expanded ? <ChevronUp size={16} /> : <ChevronDown size={16} />}
          </button>
          <button
            type="button"
            className="btn btn-danger-ghost btn-icon"
            onClick={onRemove}
            aria-label={`Eliminar recepción ${stream.stream}`}
            title="Eliminar recepción"
          >
            <Trash2 size={15} />
          </button>
        </div>
      </div>

      <VuMeter status={status} enabled={stream.enabled} kind="receive" />

      {expanded && (
        <div className="strip-drawer">
          <div className="field-grid">
            <label className="field">
              <span className="field-label">Nombre del stream</span>
              <input
                type="text"
                maxLength={16}
                className="jack-input mono"
                value={stream.stream}
                onChange={(e) => onChange({ ...stream, stream: e.target.value })}
              />
            </label>

            <label className="field">
              <span className="field-label">Solo desde IP / host (vacío = cualquiera)</span>
              <input
                type="text"
                className="jack-input mono"
                placeholder="cualquiera"
                value={stream.from}
                onChange={(e) => onChange({ ...stream, from: e.target.value })}
              />
            </label>

            {platform !== "windows" && (
              <div className="field field-full">
                <span className="field-label">Entregar como</span>
                <div className="radio-group">
                  <button
                    type="button"
                    className={`radio-pill${stream.mode === "playback" ? " selected" : ""}`}
                    onClick={() => onChange({ ...stream, mode: "playback" })}
                  >
                    Sonido en una salida
                  </button>
                  <button
                    type="button"
                    className={`radio-pill${stream.mode === "source" ? " selected" : ""}`}
                    onClick={() => onChange({ ...stream, mode: "source" })}
                  >
                    Micrófono virtual
                  </button>
                </div>
              </div>
            )}

            {(platform === "windows" || stream.mode === "playback") && (
              <label className="field field-full">
                <span className="field-label">Dispositivo de salida</span>
                <select
                  className="jack-select"
                  value={stream.output}
                  onChange={(e) => onChange({ ...stream, output: e.target.value })}
                >
                  <option value="">Salida predeterminada</option>
                  {!hasOutput && (
                    <option value={stream.output}>No disponible: {stream.output}</option>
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
              <span className="field-label">Búfer de red (latencia)</span>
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
