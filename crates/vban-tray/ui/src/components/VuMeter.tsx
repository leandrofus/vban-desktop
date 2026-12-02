import type { StreamStatus } from "../types";

const SEGMENTS = 28;

interface VuMeterProps {
  status?: StreamStatus;
  enabled: boolean;
  kind: "send" | "receive";
}

function translateDetail(detail: string): string {
  if (!detail || detail === "waiting" || detail === "disabled") return "";
  return detail
    .replace(" ch, from ", " ch · desde ")
    .replace(" ch, to ", " ch · hacia ")
    .replace("cannot resolve ", "no se resuelve ");
}

export function VuMeter({ status, enabled, kind }: VuMeterProps) {
  const level = enabled && status ? status.level : 0;
  const db = level > 0.0001 ? Math.max(-60, 20 * Math.log10(level)) : -60;
  const norm = level > 0.0001 ? Math.min(1, Math.max(0, (db + 60) / 60)) : 0;
  const litCount = Math.round(norm * SEGMENTS);

  const dbText = !enabled
    ? "OFF"
    : level > 0.0001
      ? `${db.toFixed(1)} dB`
      : "-∞ dB";

  const badLabel = kind === "send" ? "fallidos" : "perdidos";
  const detail = status ? translateDetail(status.detail) : "";

  return (
    <div className="vu-section">
      <div className="vu-bar-row">
        <div className="vu-segments" aria-label={`Nivel ${dbText}`}>
          {Array.from({ length: SEGMENTS }, (_, i) => {
            let cls = "vu-seg";
            if (i < litCount) {
              if (i >= SEGMENTS - 3) cls += " lit-red";
              else if (i >= SEGMENTS - 8) cls += " lit-yellow";
              else cls += " lit-green";
            }
            return <span key={i} className={cls} />;
          })}
        </div>
        <span className="vu-db mono">{dbText}</span>
      </div>
      <div className="vu-telemetry mono">
        <span>
          {!enabled
            ? "Deshabilitado"
            : detail || (status?.active ? "Enlazado" : "Esperando señal…")}
        </span>
        {enabled && status && (
          <span>
            {status.packets.toLocaleString()} pkt · {status.lost} {badLabel}
          </span>
        )}
      </div>
    </div>
  );
}
