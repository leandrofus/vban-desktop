import type { Translations } from "../i18n";

interface ToggleSwitchProps {
  checked: boolean;
  onChange: (next: boolean) => void;
  label: string;
  t: Translations;
}

export function ToggleSwitch({ checked, onChange, label, t }: ToggleSwitchProps) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      title={checked ? t.disableStream : t.enableStream}
      className={`power-switch${checked ? " on" : ""}`}
      onClick={() => onChange(!checked)}
    >
      <span className="power-switch-knob" />
    </button>
  );
}
