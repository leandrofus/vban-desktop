//! Command line equivalent of the window: edit the config the daemon is watching.

use vban_common::discover::discover;
use vban_common::{config_path, read_status, Config, DeviceKind, Receive, ReceiveMode, Send, Status};

const USAGE: &str = "usage:
  vband [--config FILE]          run the service
  vband status                   streams, levels and what is arriving
  vband devices                  outputs and microphones (needs the service running)
  vband discover [HOST[:PORT]]   find VBAN devices (default: LAN broadcast)
  vband receive STREAM [--from IP] [--output NODE | --mic] [--latency MS]
  vband send STREAM --to HOST[:PORT] [--monitor NODE | --source NODE]
                    [--rate HZ] [--channels N] [--format i16]
  vband remove receive|send STREAM
  vband enable|disable receive|send STREAM";

pub fn command(args: &[&str]) -> Result<(), String> {
    match args {
        ["status"] => status(&running()?),
        ["devices"] => {
            for d in running()?.devices {
                let kind = if d.kind == DeviceKind::Output { "output" } else { "input" };
                println!("{kind}\t{}\t{}", d.name, d.description);
            }
        }
        ["discover", rest @ ..] if rest.len() <= 1 => {
            let found = discover(rest.first().copied().unwrap_or(""))?;
            for (from, i) in &found {
                println!("{}\t{}\t{}\t{}", from.ip(), i.host, i.application, i.device);
            }
            eprintln!("{} device(s) answered", found.len());
        }
        ["receive", ..] | ["send", ..] | ["remove", ..] | ["enable", ..] | ["disable", ..] => {
            let path = config_path();
            let mut config = if path.exists() { Config::load(&path)? } else { Config::default() };
            apply(&mut config, args)?;
            config.save(&path)?;
            println!("saved {}", path.display());
            if read_status().is_none() {
                println!("the service is not running: start it with `vband`");
            }
        }
        _ => return Err(USAGE.into()),
    }
    Ok(())
}

/// A stream with the same name is replaced.
fn apply(config: &mut Config, args: &[&str]) -> Result<(), String> {
    match args {
        ["receive", stream, options @ ..] => {
            let mut r = Receive { stream: stream.to_string(), ..Default::default() };
            let mut it = options.iter();
            while let Some(&flag) = it.next() {
                if flag == "--mic" {
                    r.mode = ReceiveMode::Source;
                    continue;
                }
                let value = it.next().ok_or(USAGE)?.to_string();
                match flag {
                    "--from" => r.from = value,
                    "--output" => r.output = value,
                    "--latency" => r.latency_ms = value.parse().map_err(|_| "bad --latency")?,
                    _ => return Err(USAGE.into()),
                }
            }
            config.receive.retain(|x| x.stream != r.stream);
            config.receive.push(r);
        }
        ["send", stream, options @ ..] => {
            let mut s = Send { stream: stream.to_string(), ..Default::default() };
            for pair in options.chunks(2) {
                let [flag, value] = pair else { return Err(USAGE.into()) };
                match *flag {
                    "--to" => s.to = value.to_string(),
                    "--monitor" => s.capture = format!("monitor:{value}"),
                    "--source" => s.capture = format!("source:{value}"),
                    "--rate" => s.rate = value.parse().map_err(|_| "bad --rate")?,
                    "--channels" => s.channels = value.parse().map_err(|_| "bad --channels")?,
                    "--format" => s.format = value.to_string(),
                    _ => return Err(USAGE.into()),
                }
            }
            config.send.retain(|x| x.stream != s.stream);
            config.send.push(s);
        }
        ["remove", kind @ ("receive" | "send"), stream] => {
            let before = config.receive.len() + config.send.len();
            if *kind == "receive" {
                config.receive.retain(|x| x.stream != *stream);
            } else {
                config.send.retain(|x| x.stream != *stream);
            }
            if before == config.receive.len() + config.send.len() {
                return Err(format!("no {kind} stream named {stream:?}"));
            }
        }
        [action @ ("enable" | "disable"), kind @ ("receive" | "send"), stream] => {
            let enabled = *action == "enable";
            let mut found = false;
            if *kind == "receive" {
                for x in &mut config.receive {
                    if x.stream == *stream {
                        x.enabled = enabled;
                        found = true;
                    }
                }
            } else {
                for x in &mut config.send {
                    if x.stream == *stream {
                        x.enabled = enabled;
                        found = true;
                    }
                }
            }
            if !found {
                return Err(format!("no {kind} stream named {stream:?}"));
            }
        }
        _ => return Err(USAGE.into()),
    }
    Ok(())
}

fn running() -> Result<Status, String> {
    read_status().ok_or_else(|| "the service is not running".into())
}

fn status(s: &Status) {
    if let Some(e) = &s.error {
        println!("error: {e}");
    }
    for x in &s.streams {
        let db = if x.level > 0.0 { format!("{:.0} dB", 20.0 * x.level.log10()) } else { "silence".into() };
        println!("{}: {} | {db} | {} packets, {} lost", x.label, x.detail, x.packets, x.lost);
    }
    for i in &s.incoming {
        let state = if i.accepted { "received" } else { "not configured" };
        println!("incoming {:?} from {}: {} Hz, {} ch ({state})", i.stream, i.from, i.rate, i.channels);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_replaces_and_removes() {
        let mut c = Config::default();
        apply(&mut c, &["receive", "mica", "--mic", "--latency", "200"]).unwrap();
        apply(&mut c, &["receive", "mica", "--output", "easyeffects_sink"]).unwrap();
        apply(&mut c, &["send", "a", "--to", "10.0.0.1", "--monitor", "alsa_output.x"]).unwrap();
        assert_eq!(c.receive.len(), 1);
        assert_eq!((c.receive[0].mode, c.receive[0].output.as_str()), (ReceiveMode::Playback, "easyeffects_sink"));
        assert_eq!(c.send[0].capture, "monitor:alsa_output.x");
        c.validate().unwrap();
        apply(&mut c, &["remove", "send", "a"]).unwrap();
        assert!(c.send.is_empty() && apply(&mut c, &["remove", "send", "a"]).is_err());
        assert!(apply(&mut c, &["send", "a", "--to"]).is_err());
    }
}
