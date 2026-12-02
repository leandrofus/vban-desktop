//! VBAN wire protocol (spec revision 13) and the I/O-free parts of a receiver.

pub mod jitter;
pub mod ping;

pub const HEADER_LEN: usize = 28;
pub const MAX_DATA_LEN: usize = 1436;
pub const MAX_PACKET_LEN: usize = HEADER_LEN + MAX_DATA_LEN;
pub const MAX_SAMPLES: usize = 256;
pub const DEFAULT_PORT: u16 = 6980;

pub const SAMPLE_RATES: [u32; 21] = [
    6000, 12000, 24000, 48000, 96000, 192000, 384000, 8000, 16000, 32000, 64000, 128000, 256000, 512000, 11025, 22050,
    44100, 88200, 176400, 352800, 705600,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubProtocol {
    Audio,
    Serial,
    Text,
    Service,
    Other(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    pub format_sr: u8,
    pub format_nbs: u8,
    pub format_nbc: u8,
    pub format_bit: u8,
    pub name: [u8; 16],
    pub frame: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    NotVban,
    TooLong,
    NotAudio,
    UnsupportedRate(u8),
    /// 12/10 bit packing is not defined by the spec.
    UnsupportedDataType(u8),
    UnsupportedCodec(u8),
    BadLength,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for Error {}

impl Header {
    /// Split a datagram into header and payload.
    pub fn parse(packet: &[u8]) -> Result<(Header, &[u8]), Error> {
        if packet.len() < HEADER_LEN || &packet[..4] != b"VBAN" {
            return Err(Error::NotVban);
        }
        if packet.len() > MAX_PACKET_LEN {
            return Err(Error::TooLong);
        }
        let mut name = [0; 16];
        name.copy_from_slice(&packet[8..24]);
        let header = Header {
            format_sr: packet[4],
            format_nbs: packet[5],
            format_nbc: packet[6],
            format_bit: packet[7],
            name,
            frame: u32::from_le_bytes([packet[24], packet[25], packet[26], packet[27]]),
        };
        Ok((header, &packet[HEADER_LEN..]))
    }

    pub fn write(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(b"VBAN");
        out.extend_from_slice(&[self.format_sr, self.format_nbs, self.format_nbc, self.format_bit]);
        out.extend_from_slice(&self.name);
        out.extend_from_slice(&self.frame.to_le_bytes());
    }

    pub fn sub_protocol(&self) -> SubProtocol {
        match self.format_sr & 0xE0 {
            0x00 => SubProtocol::Audio,
            0x20 => SubProtocol::Serial,
            0x40 => SubProtocol::Text,
            0x60 => SubProtocol::Service,
            other => SubProtocol::Other(other),
        }
    }

    pub fn name_str(&self) -> String {
        let end = self.name.iter().position(|&b| b == 0).unwrap_or(16);
        String::from_utf8_lossy(&self.name[..end]).into_owned()
    }
}

/// Stream names are at most 16 bytes, NUL padded.
pub fn stream_name(s: &str) -> [u8; 16] {
    let mut name = [0; 16];
    let n = s.len().min(16);
    name[..n].copy_from_slice(&s.as_bytes()[..n]);
    name
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SampleFormat {
    U8,
    I16,
    I24,
    I32,
    F32,
    F64,
}

impl SampleFormat {
    pub const ALL: [SampleFormat; 6] = [Self::U8, Self::I16, Self::I24, Self::I32, Self::F32, Self::F64];

    pub fn bytes(self) -> usize {
        match self {
            Self::U8 => 1,
            Self::I16 => 2,
            Self::I24 => 3,
            Self::I32 | Self::F32 => 4,
            Self::F64 => 8,
        }
    }

    pub fn code(self) -> u8 {
        self as u8
    }

    pub fn from_code(code: u8) -> Option<Self> {
        Self::ALL.get(code as usize).copied()
    }

    fn decode(self, b: &[u8]) -> f32 {
        let v = match self {
            Self::U8 => (b[0] as f32 - 128.0) / 128.0,
            Self::I16 => i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0,
            Self::I24 => (i32::from_le_bytes([0, b[0], b[1], b[2]]) >> 8) as f32 / 8_388_608.0,
            Self::I32 => i32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f32 / 2_147_483_648.0,
            Self::F32 => f32::from_le_bytes([b[0], b[1], b[2], b[3]]),
            Self::F64 => {
                let mut a = [0; 8];
                a.copy_from_slice(&b[..8]);
                f64::from_le_bytes(a) as f32
            }
        };
        // The network must never inject NaN or huge values into the audio graph.
        if v.is_finite() {
            v.clamp(-1.0, 1.0)
        } else {
            0.0
        }
    }

    fn encode(self, v: f32, out: &mut Vec<u8>) {
        let v = if v.is_finite() { v.clamp(-1.0, 1.0) } else { 0.0 };
        // `as` saturates, so +1.0 maps to the integer maximum.
        match self {
            Self::U8 => out.push((v * 128.0 + 128.0) as u8),
            Self::I16 => out.extend_from_slice(&((v * 32768.0) as i16).to_le_bytes()),
            Self::I24 => {
                let i = ((v * 8_388_608.0) as i32).clamp(-8_388_608, 8_388_607);
                out.extend_from_slice(&i.to_le_bytes()[..3]);
            }
            Self::I32 => out.extend_from_slice(&((v * 2_147_483_648.0) as i32).to_le_bytes()),
            Self::F32 => out.extend_from_slice(&v.to_le_bytes()),
            Self::F64 => out.extend_from_slice(&(v as f64).to_le_bytes()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioFormat {
    pub rate: u32,
    pub channels: u16,
    pub sample: SampleFormat,
}

impl AudioFormat {
    /// Largest number of frames one packet may carry; 0 if a single frame does not fit.
    pub fn max_frames(&self) -> usize {
        (MAX_DATA_LEN / (self.channels.max(1) as usize * self.sample.bytes())).min(MAX_SAMPLES)
    }
}

/// Validate an audio packet and append its samples (interleaved f32) to `out`.
pub fn decode_audio(h: &Header, data: &[u8], out: &mut Vec<f32>) -> Result<AudioFormat, Error> {
    if h.sub_protocol() != SubProtocol::Audio {
        return Err(Error::NotAudio);
    }
    let sr = h.format_sr & 0x1F;
    let rate = *SAMPLE_RATES.get(sr as usize).ok_or(Error::UnsupportedRate(sr))?;
    if h.format_bit & 0xF0 != 0 {
        return Err(Error::UnsupportedCodec(h.format_bit & 0xF0));
    }
    let code = h.format_bit & 0x07;
    let sample = SampleFormat::from_code(code).ok_or(Error::UnsupportedDataType(code))?;
    let channels = h.format_nbc as u16 + 1;
    let frames = h.format_nbs as usize + 1;
    if data.len() != frames * channels as usize * sample.bytes() {
        return Err(Error::BadLength);
    }
    out.extend(data.chunks_exact(sample.bytes()).map(|b| sample.decode(b)));
    Ok(AudioFormat { rate, channels, sample })
}

/// Build one audio packet. `samples` is interleaved and holds at most `max_frames` frames.
pub fn encode_audio(
    fmt: AudioFormat,
    name: [u8; 16],
    frame: u32,
    samples: &[f32],
    out: &mut Vec<u8>,
) -> Result<(), Error> {
    let sr = SAMPLE_RATES.iter().position(|&r| r == fmt.rate).ok_or(Error::UnsupportedRate(0xFF))?;
    let channels = fmt.channels as usize;
    if !(1..=256).contains(&channels) || !samples.len().is_multiple_of(channels) {
        return Err(Error::BadLength);
    }
    let frames = samples.len() / channels;
    if frames == 0 || frames > fmt.max_frames() {
        return Err(Error::BadLength);
    }
    out.clear();
    Header {
        format_sr: sr as u8,
        format_nbs: (frames - 1) as u8,
        format_nbc: (channels - 1) as u8,
        format_bit: fmt.sample.code(),
        name,
        frame,
    }
    .write(out);
    for &s in samples {
        fmt.sample.encode(s, out);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_rate_and_format_round_trips() {
        let input = [0.0, 0.5, -0.5, -1.0, 0.25, -0.25];
        for rate in SAMPLE_RATES {
            for sample in SampleFormat::ALL {
                let fmt = AudioFormat { rate, channels: 2, sample };
                let mut pkt = Vec::new();
                encode_audio(fmt, stream_name("Stream1"), 7, &input, &mut pkt).unwrap();
                let (h, data) = Header::parse(&pkt).unwrap();
                let mut out = Vec::new();
                assert_eq!(decode_audio(&h, data, &mut out).unwrap(), fmt);
                assert_eq!((h.frame, h.name_str().as_str()), (7, "Stream1"));
                for (a, b) in input.iter().zip(&out) {
                    assert!((a - b).abs() < 0.01, "{sample:?} {a} {b}");
                }
            }
        }
    }

    #[test]
    fn known_header_bytes() {
        let fmt = AudioFormat { rate: 48000, channels: 2, sample: SampleFormat::I16 };
        let mut pkt = Vec::new();
        encode_audio(fmt, stream_name("A"), 0x01020304, &[1.0, -1.0], &mut pkt).unwrap();
        assert_eq!(&pkt[..9], b"VBAN\x03\x00\x01\x01A");
        assert_eq!(&pkt[24..], &[4, 3, 2, 1, 0xFF, 0x7F, 0x00, 0x80]);
    }

    #[test]
    fn rejects_malformed() {
        assert_eq!(Header::parse(b"VBAN").unwrap_err(), Error::NotVban);
        assert_eq!(Header::parse(&[0; 40]).unwrap_err(), Error::NotVban);
        let fmt = AudioFormat { rate: 48000, channels: 2, sample: SampleFormat::I16 };
        let mut pkt = Vec::new();
        encode_audio(fmt, stream_name("A"), 0, &[0.0; 4], &mut pkt).unwrap();
        let (h, data) = Header::parse(&pkt).unwrap();
        let mut out = Vec::new();
        assert_eq!(decode_audio(&h, &data[1..], &mut out), Err(Error::BadLength));
        assert_eq!(decode_audio(&Header { format_sr: 25, ..h }, data, &mut out), Err(Error::UnsupportedRate(25)));
        assert_eq!(decode_audio(&Header { format_bit: 6, ..h }, data, &mut out), Err(Error::UnsupportedDataType(6)));
        assert_eq!(decode_audio(&Header { format_bit: 0x11, ..h }, data, &mut out), Err(Error::UnsupportedCodec(0x10)));
        assert!(out.is_empty());
    }

    #[test]
    fn arbitrary_bytes_never_panic() {
        let mut seed = 0x2545F491u32;
        let mut out = Vec::new();
        for _ in 0..20_000 {
            let mut next = || {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                seed
            };
            let len = next() as usize % 1500;
            let mut pkt: Vec<u8> = (0..len).map(|_| next() as u8).collect();
            if pkt.len() >= 4 {
                pkt[..4].copy_from_slice(b"VBAN");
            }
            if let Ok((h, d)) = Header::parse(&pkt) {
                out.clear();
                let _ = decode_audio(&h, d, &mut out);
                let _ = ping::parse(&h, d);
            }
        }
    }
}
