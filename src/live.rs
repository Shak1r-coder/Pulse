// PresentMon v1 writes unquoted process names. Split before the PID/address
// pair to tolerate commas in executable names. Timestamps are receive times.
use std::{
    collections::{HashMap, VecDeque},
    time::{Duration, Instant},
};
#[derive(Default)]
struct Stream {
    name: String,
    last: Option<Instant>,
    smooth_ms: f64,
    times: VecDeque<f64>,
    arrivals: VecDeque<Instant>,
    batch: Vec<(Instant, f64)>,
}
#[derive(Default)]
pub struct Live {
    layout: Option<(usize, usize, usize)>,
    streams: HashMap<(u32, String), Stream>,
    pub pinned: Option<u32>,
    pub bad_header: bool,
}
pub struct Reading<'a> {
    pub pid: u32,
    pub name: &'a str,
    pub ms: f64,
    pub times: &'a VecDeque<f64>,
}
impl Live {
    #[cfg(test)]
    pub fn feed(&mut self, line: &str, now: Instant) {
        self.ingest(line, now, None);
    }
    pub fn ingest(&mut self, line: &str, now: Instant, capture: Option<u32>) {
        let line = line.trim_start_matches('\u{feff}');
        let mut fields = line.split(',').map(|s| s.trim().trim_matches('"'));
        let Some(first) = fields.next() else { return };
        if first.eq_ignore_ascii_case("Application")
            && line.to_ascii_lowercase().contains("processid")
        {
            let index = |name: &str| {
                fields
                    .clone()
                    .position(|s| s.eq_ignore_ascii_case(name))
                    .map(|n| n + 1)
            };
            self.layout = index("ProcessID")
                .zip(index("SwapChainAddress"))
                .zip(index("msBetweenPresents").or_else(|| index("FrameTime")))
                .map(|((p, c), t)| (p, c, t));
            self.bad_header = self.layout.is_none();
            return;
        }
        let Some((p, c, t)) = self.layout else { return };
        let parts: Vec<_> = line
            .split(',')
            .map(|s| s.trim().trim_matches('"'))
            .collect();
        let mut offset = 0;
        if p == 1 && c == 2 {
            while parts
                .get(c + offset)
                .is_some_and(|z| !z.to_ascii_lowercase().starts_with("0x"))
                && parts
                    .get(p + offset)
                    .and_then(|s| s.parse::<u32>().ok())
                    .is_none()
            {
                offset += 1
            }
        }
        let Some(pid) = parts.get(p + offset).and_then(|z| z.parse::<u32>().ok()) else {
            return;
        };
        let Some(ms) = parts
            .get(t + offset)
            .and_then(|z| z.parse::<f64>().ok())
            .filter(|n| n.is_finite() && *n > 0.)
        else {
            return;
        };
        let Some(chain) = parts.get(c + offset) else {
            return;
        };
        if pid == 0 || pid == std::process::id() {
            return;
        }
        let stream = self.streams.entry((pid, chain.to_string())).or_default();
        if stream.last.is_none() {
            stream.name = parts[..=offset].join(",")
        }
        // Filter frame duration, not FPS. A short time constant keeps the response
        // similar at both 60 and 240 Hz. Preserve raw samples for 1% lows.
        if stream
            .last
            .is_none_or(|prev| now.duration_since(prev) > Duration::from_millis(1500))
        {
            stream.times.clear();
            stream.smooth_ms = ms;
        } else {
            let alpha = 1.0 - (-stream.smooth_ms / 110.0).exp();
            stream.smooth_ms += alpha * (ms - stream.smooth_ms);
        }
        stream.last = Some(now);
        stream.times.push_back(ms);
        if stream.times.len() > 3000 {
            stream.times.pop_front();
        }
        stream.arrivals.push_back(now);
        if capture == Some(pid) {
            stream.batch.push((now, ms));
        }
    }
    // Choose the same dominant swap chain as the live display once per batch.
    pub fn collect(&mut self, pid: u32, session: &mut crate::session::Session) {
        let best = self
            .streams
            .iter()
            .filter(|(k, _)| k.0 == pid)
            .max_by_key(|(k, s)| (s.arrivals.len(), s.last, &k.1))
            .map(|(k, _)| k.clone());
        for (key, s) in &mut self.streams {
            if Some(key) == best.as_ref() {
                for &(time, ms) in &s.batch {
                    session.add(pid, time, ms);
                }
            }
            s.batch.clear();
        }
    }
    pub fn expire(&mut self, now: Instant) {
        self.streams.retain(|_, s| {
            while s
                .arrivals
                .front()
                .is_some_and(|x| now.duration_since(*x) > Duration::from_millis(350))
            {
                s.arrivals.pop_front();
            }
            s.last
                .is_some_and(|x| now.duration_since(x) < Duration::from_millis(1500))
        });
    }
    pub fn cycle(&mut self) {
        let mut ids: Vec<_> = self.streams.keys().map(|k| k.0).collect();
        ids.sort_unstable();
        ids.dedup();
        self.pinned = ids.into_iter().find(|id| *id > self.pinned.unwrap_or(0));
    }
    pub fn reading(&self, foreground: u32) -> Option<Reading<'_>> {
        let pid = self.pinned.unwrap_or(foreground);
        let (_, s) = self
            .streams
            .iter()
            .filter(|(k, _)| k.0 == pid)
            .max_by_key(|(k, s)| (s.arrivals.len(), s.last, &k.1))?;
        Some(Reading {
            pid,
            name: &s.name,
            ms: s.smooth_ms,
            times: &s.times,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const HEADER:&str="Application,ProcessID,SwapChainAddress,Runtime,SyncInterval,PresentFlags,Dropped,TimeInSeconds,msInPresentAPI,msBetweenPresents";
    #[test]
    fn immediate() {
        let mut l = Live::default();
        let t = Instant::now();
        l.feed(HEADER, t);
        l.feed("game.exe,420001,0x01,DXGI,0,0,0,1,0,10.0", t);
        assert_eq!(1000. / l.reading(420001).unwrap().ms, 100.);
        l.feed("game.exe,420001,0x01,DXGI,0,0,0,1,0,5.0", t);
        let r = l.reading(420001).unwrap();
        assert_eq!(r.times.len(), 2);
        assert!((100.0..200.0).contains(&(1000. / r.ms)));
        assert_eq!(r.times.back(), Some(&5.));
        assert_eq!(r.name, "game.exe");
        assert_eq!(r.pid, 420001);
        assert!(l.reading(999).is_none());
        l.expire(t + Duration::from_secs(2));
        assert!(l.reading(420001).is_none());
    }
    #[test]
    fn switch_and_pin() {
        let mut l = Live::default();
        let t = Instant::now();
        l.feed(
            "\u{feff}Application,ProcessID,SwapChainAddress,FrameTime",
            t,
        );
        for row in [
            "a.exe,420001,0x1,100",
            "a.exe,420001,0x2,6",
            "a.exe,420001,0x2,7",
            "b,c.exe,420002,0x3,4",
            "a.exe,420001,0x2,NaN",
        ] {
            l.feed(row, t)
        }
        assert!((6.0..7.0).contains(&l.reading(420001).unwrap().ms));
        l.cycle();
        assert_eq!(l.reading(420002).unwrap().pid, 420001);
        l.cycle();
        assert_eq!(l.reading(420001).unwrap().name, "b,c.exe");
        l.cycle();
        assert_eq!(l.pinned, None);
    }
    #[test]
    fn reject_bad_header() {
        let mut l = Live::default();
        l.feed("Application,ProcessID,Other", Instant::now());
        assert!(l.bad_header);
    }
}

#[test]
fn smooth_220_to_180() {
    let mut l = Live::default();
    let mut now = Instant::now();
    l.feed(
        "Application,ProcessID,SwapChainAddress,msBetweenPresents",
        now,
    );
    let mut prev = 220.0;
    for i in 0..100 {
        let fps = if i == 0 { 220.0 } else { 180.0 };
        now += Duration::from_secs_f64(1.0 / fps);
        l.feed(&format!("game.exe,420001,0x1,{}", 1000.0 / fps), now);
        let value = 1000.0 / l.reading(420001).unwrap().ms;
        assert!(value <= prev + 0.0001 && value >= 180.0 && prev - value < 3.0);
        prev = value;
    }
    assert!(prev < 180.5);
}

// PresentMon can deliver several frames together. Ease only the rendered
// value between batches, without changing the raw lows or the CSV samples.
pub fn displayed_interval(
    previous: Option<f64>,
    latest: Option<f64>,
    elapsed: Duration,
) -> Option<f64> {
    let target = latest?;
    let Some(old) = previous else {
        return Some(target);
    };
    if elapsed > Duration::from_millis(500) {
        return Some(target);
    }
    let fraction = 1.0 - (-elapsed.as_secs_f64() / 0.075).exp();
    Some(old + fraction * (target - old))
}
#[test]
fn batch_transition() {
    let dt = Duration::from_millis(33);
    let target = Some(1000.0 / 180.0);
    assert_eq!(displayed_interval(None, target, dt), target);
    let mut ms = Some(1000.0 / 220.0);
    for i in 0..12 {
        ms = displayed_interval(ms, target, dt);
        let fps = 1000.0 / ms.unwrap();
        if i == 0 {
            assert!(fps > 200. && fps < 220.)
        }
        if i == 11 {
            assert!((fps - 180.).abs() < 0.5)
        }
    }
    assert_eq!(displayed_interval(ms, None, dt), None);
}

#[test]
fn session_uses_only_new_raw_frames_from_dominant_chain() {
    let mut l = Live::default();
    let mut s = crate::session::Session::default();
    let t = Instant::now();
    l.feed("Application,ProcessID,SwapChainAddress,FrameTime", t);
    l.feed("game,420001,0x1,300", t);
    s.start(t);
    for line in [
        "game,420001,0x1,5",
        "game,420001,0x1,15",
        "game,420001,0x2,999",
        "other,420002,0x2,333",
    ] {
        l.ingest(line, t, Some(420001));
    }
    l.collect(420001, &mut s);
    assert_eq!(s.summary(t).ms, Some(10.));
    assert_eq!(s.summary(t).frames, 2);
    s.reset(t);
    l.collect(420001, &mut s);
    assert_eq!(s.summary(t).frames, 0);
}
