//! SERVICE sub protocol, identification PING0.

use crate::{stream_name, Header, SubProtocol, HEADER_LEN};

pub const PING0_LEN: usize = 676;
pub const TYPE_RECEPTOR: u32 = 0x01;
pub const TYPE_TRANSMITTER: u32 = 0x02;
pub const TYPE_VIRTUAL_DEVICE: u32 = 0x10;
pub const FEATURE_AUDIO: u32 = 0x01;
const SERVICE: u8 = 0x60;
const REPLY: u8 = 0x80;

// Offsets inside VBAN_PING0.
const DEVICE: usize = 164;
const MANUFACTURER: usize = 228;
const APPLICATION: usize = 292;
const HOST: usize = 356;
const USER: usize = 420;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Info {
    pub bit_type: u32,
    pub features: u32,
    pub preferred_rate: u32,
    pub version: [u8; 4],
    pub device: String,
    pub manufacturer: String,
    pub application: String,
    pub host: String,
    pub user: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ping {
    pub reply: bool,
    pub id: u32,
    pub info: Info,
}

fn put(buf: &mut [u8], at: usize, len: usize, s: &str) {
    // Keep a terminating NUL and do not cut a UTF-8 character in half.
    let mut n = s.len().min(len - 1);
    while !s.is_char_boundary(n) {
        n -= 1;
    }
    buf[at..at + n].copy_from_slice(&s.as_bytes()[..n]);
}

fn get(buf: &[u8], at: usize, len: usize) -> String {
    let field = &buf[at..at + len];
    let end = field.iter().position(|&b| b == 0).unwrap_or(len);
    String::from_utf8_lossy(&field[..end]).chars().filter(|c| !c.is_control()).collect()
}

pub fn encode(reply: bool, id: u32, info: &Info) -> Vec<u8> {
    let mut out = Vec::with_capacity(HEADER_LEN + PING0_LEN);
    Header {
        format_sr: SERVICE,
        format_nbs: if reply { REPLY } else { 0 },
        format_nbc: 0,
        format_bit: 0,
        name: stream_name("VBAN Service"),
        frame: id,
    }
    .write(&mut out);
    let mut d = [0u8; PING0_LEN];
    d[0..4].copy_from_slice(&info.bit_type.to_le_bytes());
    d[4..8].copy_from_slice(&info.features.to_le_bytes());
    d[12..16].copy_from_slice(&info.preferred_rate.to_le_bytes());
    d[16..20].copy_from_slice(&6000u32.to_le_bytes());
    d[20..24].copy_from_slice(&705_600u32.to_le_bytes());
    d[28..32].copy_from_slice(&info.version);
    put(&mut d, DEVICE, 64, &info.device);
    put(&mut d, MANUFACTURER, 64, &info.manufacturer);
    put(&mut d, APPLICATION, 64, &info.application);
    put(&mut d, HOST, 64, &info.host);
    put(&mut d, USER, 128, &info.user);
    out.extend_from_slice(&d);
    out
}

/// `None` unless this is a full-size PING0. Requiring the full size means a reply
/// is never larger than its request, so we cannot be used for amplification.
pub fn parse(h: &Header, d: &[u8]) -> Option<Ping> {
    if h.sub_protocol() != SubProtocol::Service
        || h.format_nbc != 0
        || h.format_nbs & !REPLY != 0
        || d.len() < PING0_LEN
    {
        return None;
    }
    let word = |at: usize| u32::from_le_bytes([d[at], d[at + 1], d[at + 2], d[at + 3]]);
    Some(Ping {
        reply: h.format_nbs & REPLY != 0,
        id: h.frame,
        info: Info {
            bit_type: word(0),
            features: word(4),
            preferred_rate: word(12),
            version: [d[28], d[29], d[30], d[31]],
            device: get(d, DEVICE, 64),
            manufacturer: get(d, MANUFACTURER, 64),
            application: get(d, APPLICATION, 64),
            host: get(d, HOST, 64),
            user: get(d, USER, 128),
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_size() {
        let info = Info {
            bit_type: TYPE_RECEPTOR,
            features: FEATURE_AUDIO,
            preferred_rate: 48000,
            device: "ñ".repeat(80),
            host: "lucius".into(),
            ..Default::default()
        };
        let pkt = encode(true, 9, &info);
        assert_eq!(pkt.len(), 28 + 676);
        assert_eq!(&pkt[4..8], &[0x60, 0x80, 0, 0]);
        let (h, d) = Header::parse(&pkt).unwrap();
        let p = parse(&h, d).unwrap();
        assert!(p.reply && p.id == 9 && p.info.host == "lucius");
        assert_eq!(p.info.device, "ñ".repeat(31));
        assert!(parse(&h, &d[..100]).is_none());
    }
}
