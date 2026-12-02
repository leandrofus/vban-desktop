//! Configuration and status files shared by the daemon and the tray.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use vban_proto::{AudioFormat, SampleFormat, DEFAULT_PORT, SAMPLE_RATES};

/// PipeWire limit.
pub const MAX_CHANNELS: u16 = 64;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// Name announced in ping replies.
    pub name: String,
    pub bind: String,
    pub port: u16,
    /// Answer VBAN identification pings.
    pub discoverable: bool,
    pub receive: Vec<Receive>,
    pub send: Vec<Send>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            name: "vban-desktop".into(),
            bind: "0.0.0.0".into(),
            port: DEFAULT_PORT,
            discoverable: true,
            receive: vec![Receive::default()],
            send: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum ReceiveMode {
    /// A virtual microphone other applications can record from.
    #[default]
    Source,
    /// Play straight to the default output.
    Playback,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Receive {
    pub stream: String,
    /// Only accept this sender (host or IP). Empty accepts anyone.
    pub from: String,
    pub mode: ReceiveMode,
    /// Buffered audio. Raise it for internet links.
    pub latency_ms: u32,
}

impl Default for Receive {
    fn default() -> Self {
        Self { stream: "Stream1".into(), from: String::new(), mode: ReceiveMode::Source, latency_ms: 60 }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Send {
    pub stream: String,
    /// "host" or "host:port".
    pub to: String,
    pub rate: u32,
    pub channels: u16,
    /// u8, i16, i24, i32, f32 or f64.
    pub format: String,
}

impl Default for Send {
    fn default() -> Self {
        Self { stream: "Stream1".into(), to: String::new(), rate: 48000, channels: 2, format: "i16".into() }
    }
}

pub fn sample_format(s: &str) -> Option<SampleFormat> {
    SampleFormat::ALL.into_iter().find(|f| format!("{f:?}").eq_ignore_ascii_case(s))
}

impl Send {
    pub fn audio_format(&self) -> Result<AudioFormat, String> {
        let sample = sample_format(&self.format).ok_or_else(|| format!("unknown format {:?}", self.format))?;
        if !SAMPLE_RATES.contains(&self.rate) {
            return Err(format!("{} Hz is not a VBAN sample rate", self.rate));
        }
        let fmt = AudioFormat { rate: self.rate, channels: self.channels, sample };
        if !(1..=MAX_CHANNELS).contains(&self.channels) || fmt.max_frames() == 0 {
            return Err(format!("{} channels is not supported", self.channels));
        }
        Ok(fmt)
    }

    pub fn target(&self) -> String {
        let has_port = self
            .to
            .rsplit_once(':')
            .is_some_and(|(h, p)| p.parse::<u16>().is_ok() && (!h.contains(':') || h.ends_with(']')));
        if has_port {
            self.to.clone()
        } else if self.to.contains(':') && !self.to.starts_with('[') {
            format!("[{}]:{DEFAULT_PORT}", self.to)
        } else {
            format!("{}:{DEFAULT_PORT}", self.to)
        }
    }
}

impl Config {
    pub fn validate(&self) -> Result<(), String> {
        let name_ok = |s: &str| (1..=16).contains(&s.len()) && s.is_ascii() && !s.contains('\0');
        let mut seen = HashSet::new();
        for r in &self.receive {
            if !name_ok(&r.stream) {
                return Err(format!("stream name {:?} must be 1-16 ASCII characters", r.stream));
            }
            if !(5..=2000).contains(&r.latency_ms) {
                return Err("latency_ms must be between 5 and 2000".into());
            }
            if !seen.insert((&r.stream, &r.from)) {
                return Err(format!("receive stream {:?} is repeated", r.stream));
            }
        }
        for s in &self.send {
            if !name_ok(&s.stream) {
                return Err(format!("stream name {:?} must be 1-16 ASCII characters", s.stream));
            }
            if s.to.is_empty() {
                return Err(format!("send stream {:?} has no destination", s.stream));
            }
            s.audio_format()?;
        }
        Ok(())
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let cfg: Config = toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        cfg.validate()?;
        Ok(cfg)
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        self.validate()?;
        let text = toml::to_string_pretty(self).map_err(|e| e.to_string())?;
        write_atomic(path, text.as_bytes()).map_err(|e| format!("{}: {e}", path.display()))
    }
}

pub fn write_atomic(path: &Path, data: &[u8]) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, data)?;
    std::fs::rename(tmp, path)
}

pub fn config_path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"));
    base.join("vban-desktop/config.toml")
}

pub fn status_path() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("vban-desktop.status.json")
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Status {
    pub error: Option<String>,
    pub streams: Vec<StreamStatus>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StreamStatus {
    pub label: String,
    pub detail: String,
    pub packets: u64,
    pub lost: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_round_trips() {
        let c = Config::default();
        c.validate().unwrap();
        assert_eq!(toml::from_str::<Config>(&toml::to_string(&c).unwrap()).unwrap(), c);
    }

    #[test]
    fn send_targets() {
        let t = |to: &str| Send { to: to.into(), ..Default::default() }.target();
        assert_eq!(t("pc"), "pc:6980");
        assert_eq!(t("10.0.0.2:7000"), "10.0.0.2:7000");
        assert_eq!(t("fe80::1"), "[fe80::1]:6980");
        assert_eq!(t("[::1]:7000"), "[::1]:7000");
    }
}
