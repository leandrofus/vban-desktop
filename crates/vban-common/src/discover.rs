//! VBAN identification (PING0): who we are and who else is out there.

use std::net::{SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

use vban_proto::{ping, Header, DEFAULT_PORT};

pub fn hostname() -> String {
    #[cfg(windows)]
    {
        std::env::var("COMPUTERNAME").unwrap_or_default().trim().to_string()
    }
    #[cfg(not(windows))]
    {
        std::fs::read_to_string("/etc/hostname").unwrap_or_default().trim().to_string()
    }
}

pub fn info(name: &str, bit_type: u32) -> ping::Info {
    ping::Info {
        bit_type: bit_type | ping::TYPE_VIRTUAL_DEVICE,
        features: ping::FEATURE_AUDIO,
        preferred_rate: 48000,
        version: [0, 2, 0, 0],
        device: name.into(),
        manufacturer: "vban-desktop".into(),
        application: "vband".into(),
        host: hostname(),
        user: std::env::var("USER").or_else(|_| std::env::var("USERNAME")).unwrap_or_default(),
    }
}

/// Ask for two seconds. `to` is "host[:port]", or empty for a LAN broadcast.
pub fn discover(to: &str) -> Result<Vec<(SocketAddr, ping::Info)>, String> {
    let to = if to.is_empty() {
        format!("255.255.255.255:{DEFAULT_PORT}")
    } else {
        crate::Send { to: to.into(), ..Default::default() }.target()
    };
    let err = |e: std::io::Error| e.to_string();
    let socket = UdpSocket::bind("0.0.0.0:0").map_err(err)?;
    socket.set_broadcast(true).map_err(err)?;
    socket.set_read_timeout(Some(Duration::from_millis(100))).map_err(err)?;
    let id = std::process::id();
    socket.send_to(&ping::encode(false, id, &info("discover", 0)), to).map_err(err)?;
    let end = Instant::now() + Duration::from_secs(2);
    let mut buf = [0u8; 1500];
    let mut found: Vec<(SocketAddr, ping::Info)> = Vec::new();
    while Instant::now() < end && found.len() < 64 {
        let Ok((len, from)) = socket.recv_from(&mut buf) else { continue };
        let Ok((h, d)) = Header::parse(&buf[..len]) else { continue };
        if let Some(p) = ping::parse(&h, d).filter(|p| p.reply && p.id == id) {
            if !found.iter().any(|f| f.0 == from) {
                found.push((from, p.info));
            }
        }
    }
    Ok(found)
}
