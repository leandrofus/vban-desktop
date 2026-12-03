//! Configuration and status files shared by the daemon and the tray.

pub mod discover;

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
    /// UI and tray language ("en", "es", or empty for system auto-detect).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub language: String,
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
            language: String::new(),
            receive: Vec::new(),
            send: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum ReceiveMode {
    /// A virtual microphone other applications can record from.
    Source,
    /// Play to an output device.
    #[default]
    Playback,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Receive {
    pub stream: String,
    /// Only accept this sender (host or IP). Empty accepts anyone.
    pub from: String,
    pub mode: ReceiveMode,
    /// PipeWire node name to play to in playback mode. Empty is the default output.
    pub output: String,
    /// Buffered audio. Raise it for internet links.
    pub latency_ms: u32,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

impl Default for Receive {
    fn default() -> Self {
        Self {
            stream: "Stream1".into(),
            from: String::new(),
            mode: ReceiveMode::Playback,
            output: String::new(),
            latency_ms: 60,
            enabled: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Send {
    pub stream: String,
    /// "host" or "host:port".
    pub to: String,
    /// Empty: a virtual output. "monitor:NODE": what that output plays.
    /// "source:NODE": that microphone.
    pub capture: String,
    pub rate: u32,
    pub channels: u16,
    /// u8, i16, i24, i32, f32 or f64.
    pub format: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

impl Default for Send {
    fn default() -> Self {
        Self {
            stream: "Stream1".into(),
            to: String::new(),
            capture: String::new(),
            rate: 48000,
            channels: 2,
            format: "i16".into(),
            enabled: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Capture<'a> {
    VirtualSink,
    Monitor(&'a str),
    Source(&'a str),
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

    pub fn capture(&self) -> Result<Capture<'_>, String> {
        match self.capture.split_once(':') {
            None if self.capture.is_empty() => Ok(Capture::VirtualSink),
            Some(("monitor", node)) if !node.is_empty() => Ok(Capture::Monitor(node)),
            Some(("source", node)) if !node.is_empty() => Ok(Capture::Source(node)),
            _ => Err(format!("capture {:?} must be empty, monitor:NODE or source:NODE", self.capture)),
        }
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
            s.capture()?;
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
    #[cfg(windows)]
    {
        // Another process reading the file can briefly cause PermissionDenied on Windows.
        for attempt in 0..5 {
            match std::fs::rename(&tmp, path) {
                Ok(()) => return Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied && attempt < 4 => {
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
                Err(e) => {
                    let _ = std::fs::remove_file(&tmp);
                    return Err(e);
                }
            }
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        std::fs::rename(tmp, path)
    }
}

pub fn config_path() -> PathBuf {
    #[cfg(windows)]
    {
        let base = std::env::var_os("APPDATA")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("vban-desktop").join("config.toml")
    }
    #[cfg(not(windows))]
    {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"));
        base.join("vban-desktop/config.toml")
    }
}

pub fn status_path() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("vban-desktop.status.json")
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Status {
    pub error: Option<String>,
    /// Configured receive streams first, then send streams, in config order.
    pub streams: Vec<StreamStatus>,
    /// Streams arriving on the port, whether or not they are configured.
    pub incoming: Vec<Incoming>,
    /// Audio devices of this machine.
    pub devices: Vec<Device>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct StreamStatus {
    pub label: String,
    pub detail: String,
    pub enabled: bool,
    pub active: bool,
    pub packets: u64,
    pub lost: u64,
    /// Peak sample (0..1) since the previous update.
    pub level: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Incoming {
    pub stream: String,
    pub from: String,
    pub rate: u32,
    pub channels: u16,
    pub accepted: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum DeviceKind {
    Output,
    Input,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Device {
    pub kind: DeviceKind,
    /// PipeWire node name, stable across restarts.
    pub name: String,
    pub description: String,
}

pub fn read_status() -> Option<Status> {
    let path = status_path();
    // The daemon rewrites it several times a second, so an old file means it is gone.
    let modified = std::fs::metadata(&path).ok()?.modified().ok()?;
    if modified.elapsed().unwrap_or_default() > std::time::Duration::from_secs(4) {
        return None;
    }
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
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
    fn capture_syntax() {
        let c = |v: &str| Send { capture: v.into(), ..Default::default() };
        assert_eq!(c("").capture(), Ok(Capture::VirtualSink));
        assert_eq!(c("monitor:a.b").capture(), Ok(Capture::Monitor("a.b")));
        assert_eq!(c("source:mic").capture(), Ok(Capture::Source("mic")));
        assert!(c("monitor:").capture().is_err() && c("speakers").capture().is_err());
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
