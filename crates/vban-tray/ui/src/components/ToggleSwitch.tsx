interface ToggleSwitchProps {
  checked: boolean;
  onChange: (next: boolean) => void;
  label: string;
}

export function ToggleSwitch({ checked, onChange, label }: ToggleSwitchProps) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      title={checked ? "Deshabilitar stream" : "Habilitar stream"}
      className={`power-switch${checked ? " on" : ""}`}
      onClick={() => onChange(!checked)}
    >
      <span className="power-switch-knob" />
    </button>
  );
}
