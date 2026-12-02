//! Packet reordering and clock-drift compensation. Everything here is bounded.

use std::collections::HashMap;
use std::time::{Duration, Instant};

/// A jump larger than this means the sender restarted, not that packets were lost.
const RESYNC: i32 = 1000;
/// Never synthesize more than this many packets of silence for one gap.
const MAX_CONCEAL: u32 = 16;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Stats {
    pub received: u64,
    pub lost: u64,
    pub late: u64,
}

pub struct Reorder {
    next: Option<u32>,
    held: HashMap<u32, (Instant, Vec<f32>)>,
    window: usize,
    max_wait: Duration,
    packet_len: usize,
    pub stats: Stats,
}

impl Reorder {
    pub fn new(window: usize, max_wait: Duration) -> Self {
        Self {
            next: None,
            held: HashMap::new(),
            window: window.max(1),
            max_wait,
            packet_len: 0,
            stats: Stats::default(),
        }
    }

    /// Feed one packet; `sink` receives samples in order.
    pub fn push(&mut self, frame: u32, samples: Vec<f32>, now: Instant, sink: &mut impl FnMut(&[f32])) {
        let next = *self.next.get_or_insert(frame);
        let ahead = frame.wrapping_sub(next) as i32;
        if ahead.unsigned_abs() > RESYNC as u32 {
            self.held.clear();
            self.next = Some(frame);
        } else if ahead < 0 {
            self.stats.late += 1;
            return;
        }
        self.stats.received += 1;
        self.packet_len = samples.len();
        self.held.insert(frame, (now, samples));
        self.drain(sink);
        while self.held.len() > self.window {
            self.skip_gap(sink);
        }
    }

    /// Give up on missing packets once the ones behind them have waited too long.
    pub fn poll(&mut self, now: Instant, sink: &mut impl FnMut(&[f32])) {
        while self.held.values().any(|(t, _)| now.duration_since(*t) >= self.max_wait) {
            self.skip_gap(sink);
        }
    }

    fn drain(&mut self, sink: &mut impl FnMut(&[f32])) {
        while let Some(next) = self.next {
            let Some((_, samples)) = self.held.remove(&next) else {
                break;
            };
            sink(&samples);
            self.next = Some(next.wrapping_add(1));
        }
    }

    fn skip_gap(&mut self, sink: &mut impl FnMut(&[f32])) {
        let Some(next) = self.next else { return };
        let Some(gap) = self.held.keys().map(|k| k.wrapping_sub(next)).min() else {
            return;
        };
        self.stats.lost += gap as u64;
        let silence = vec![0.0; self.packet_len];
        for _ in 0..gap.min(MAX_CONCEAL) {
            sink(&silence);
        }
        self.next = Some(next.wrapping_add(gap));
        self.drain(sink);
    }
}

/// Reads a FIFO of interleaved frames at a rate nudged by at most 0.5 % so its
/// fill level stays at the target despite sender and sound card clocks differing.
pub struct DriftReader {
    channels: usize,
    target: usize,
    prev: Vec<f32>,
    next: Vec<f32>,
    phase: f64,
    fill: f64,
    playing: bool,
}

impl DriftReader {
    pub fn new(channels: usize, target_frames: usize) -> Self {
        Self {
            channels,
            target: target_frames.max(1),
            prev: vec![0.0; channels],
            next: vec![0.0; channels],
            phase: 0.0,
            fill: 0.0,
            playing: false,
        }
    }

    /// Fill `out` completely. `available` is the number of samples queued and `pop`
    /// takes one. Does not allocate, so it is safe on the realtime thread.
    pub fn read(&mut self, out: &mut [f32], mut available: usize, mut pop: impl FnMut() -> f32) {
        let ch = self.channels;
        let frames = out.len() / ch;
        // The target must cover at least one device period.
        let target = self.target.max(frames + frames / 2);
        let queued = available / ch;
        if !self.playing {
            if queued < target {
                out.fill(0.0);
                return;
            }
            self.playing = true;
            self.fill = target as f64;
        }
        // A burst after a network stall: drop old audio instead of keeping the delay.
        if queued > target * 3 {
            for _ in 0..(queued - target) * ch {
                pop();
                available -= 1;
            }
            self.fill = target as f64;
        }
        self.fill += 0.05 * ((available / ch) as f64 - self.fill);
        let error = (self.fill - target as f64) / target as f64;
        let step = 1.0 + (error * 0.01).clamp(-0.005, 0.005);

        for (i, frame) in out.chunks_exact_mut(ch).enumerate() {
            while self.phase >= 1.0 {
                if available < ch {
                    // Underrun: go silent and buffer up again.
                    self.playing = false;
                    out[i * ch..].fill(0.0);
                    return;
                }
                std::mem::swap(&mut self.prev, &mut self.next);
                for s in &mut self.next {
                    *s = pop();
                }
                available -= ch;
                self.phase -= 1.0;
            }
            let t = self.phase as f32;
            for (c, s) in frame.iter_mut().enumerate() {
                *s = self.prev[c] + (self.next[c] - self.prev[c]) * t;
            }
            self.phase += step;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    fn run(order: &[u32], window: usize) -> (Vec<f32>, Stats) {
        let mut r = Reorder::new(window, Duration::from_secs(1));
        let mut out = Vec::new();
        for &n in order {
            r.push(n, vec![n as f32], Instant::now(), &mut |s| out.extend_from_slice(s));
        }
        (out, r.stats)
    }

    #[test]
    fn reorders_and_drops_duplicates() {
        let (out, st) = run(&[1, 3, 2, 2, 4], 4);
        assert_eq!(out, [1.0, 2.0, 3.0, 4.0]);
        assert_eq!((st.late, st.lost), (1, 0));
    }

    #[test]
    fn conceals_loss_and_wraps() {
        let (out, st) = run(&[u32::MAX, 1, 2], 1);
        assert_eq!(out, [u32::MAX as f32, 0.0, 1.0, 2.0]);
        assert_eq!(st.lost, 1);
    }

    #[test]
    fn resyncs_after_sender_restart() {
        let (out, _) = run(&[50_000, 0, 1], 4);
        assert_eq!(out, [50_000.0, 0.0, 1.0]);
    }

    #[test]
    fn deadline_releases_held_packets() {
        let mut r = Reorder::new(8, Duration::from_millis(20));
        let t = Instant::now();
        let mut out = Vec::new();
        r.push(0, vec![1.0], t, &mut |s| out.extend_from_slice(s));
        r.push(2, vec![3.0], t, &mut |s| out.extend_from_slice(s));
        r.poll(t + Duration::from_millis(30), &mut |s| out.extend_from_slice(s));
        assert_eq!(out, [1.0, 0.0, 3.0]);
    }

    /// Ten minutes with the sender 0.1 % fast or slow: no underrun, bounded queue.
    #[test]
    fn absorbs_clock_drift() {
        for produced in [480.48_f64, 479.52] {
            let mut reader = DriftReader::new(1, 2400);
            let mut q: VecDeque<f32> = VecDeque::new();
            let (mut acc, mut max, mut silent) = (0.0, 0, 0);
            let mut out = [0.0; 480];
            for i in 0..60_000 {
                acc += produced;
                while acc >= 1.0 {
                    q.push_back(0.5);
                    acc -= 1.0;
                }
                let n = q.len();
                reader.read(&mut out, n, || q.pop_front().unwrap());
                if i > 100 {
                    max = max.max(q.len());
                    silent += out.iter().filter(|&&s| s == 0.0).count();
                }
            }
            assert_eq!(silent, 0);
            assert!(max < 4800, "{max}");
        }
    }
}
