import type { Translations } from "../i18n";
import type { StreamStatus } from "../types";

const SEGMENTS = 28;

interface VuMeterProps {
  status?: StreamStatus;
  enabled: boolean;
  kind: "send" | "receive";
  t: Translations;
}

export function VuMeter({ status, enabled, kind, t }: VuMeterProps) {
  const level = enabled && status ? status.level : 0;
  const db = level > 0.0001 ? Math.max(-60, 20 * Math.log10(level)) : -60;
  const norm = level > 0.0001 ? Math.min(1, Math.max(0, (db + 60) / 60)) : 0;
  const litCount = Math.round(norm * SEGMENTS);

  const dbText = !enabled
    ? t.badgeOff
    : level > 0.0001
      ? `${db.toFixed(1)} dB`
      : "-∞ dB";

  const badLabel = kind === "send" ? t.failedPackets : t.lostPackets;
  const detail = status ? t.translateDetail(status.detail) : "";

  return (
    <div className="vu-section">
      <div className="vu-bar-row">
        <div className="vu-segments" aria-label={t.levelAria(dbText)}>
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
            ? t.disabled
            : detail || (status?.active ? t.linked : t.waitingSignal)}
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
