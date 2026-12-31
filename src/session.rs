// Raw intervals only. Positive finite f64 bit patterns sort in numeric order.
// Count equal durations together; never sort the whole session on a repaint.
use std::{
    collections::BTreeMap,
    time::{Duration, Instant},
};

#[derive(Default)]
pub struct Session {
    pub id: u64,
    started: Option<Instant>,
    stopped: Option<Instant>,
    pub pid: Option<u32>,
    frames: u64,
    total: f64,
    durations: BTreeMap<u64, u64>,
}

#[derive(Default, Debug, PartialEq)]
pub struct Summary {
    pub duration: Duration,
    pub frames: u64,
    pub fps: Option<f64>,
    pub ms: Option<f64>,
    pub low: Option<f64>,
}

impl Session {
    pub fn running(&self) -> bool {
        self.started.is_some() && self.stopped.is_none()
    }
    pub fn start(&mut self, now: Instant) {
        *self = Self {
            id: self.id + 1,
            started: Some(now),
            ..Self::default()
        };
    }
    pub fn stop(&mut self, now: Instant) {
        if self.running() {
            self.stopped = Some(now);
        }
    }
    pub fn reset(&mut self, now: Instant) {
        if self.running() {
            self.start(now)
        } else {
            *self = Self {
                id: self.id,
                ..Self::default()
            };
        }
    }
    pub fn add(&mut self, pid: u32, at: Instant, ms: f64) {
        if !self.running()
            || self.started.is_none_or(|start| at < start)
            || pid == 0
            || self.pid.is_some_and(|p| p != pid)
            || !ms.is_finite()
            || ms <= 0.
        {
            return;
        }
        self.pid = Some(pid);
        self.frames += 1;
        self.total += ms;
        *self.durations.entry(ms.to_bits()).or_default() += 1;
    }
    fn low(&self) -> Option<f64> {
        if self.frames < 100 {
            return None;
        }
        let slow = self.frames.div_ceil(100);
        let mut left = slow;
        let mut sum = 0.;
        for (&bits, &count) in self.durations.iter().rev() {
            let take = count.min(left);
            sum += f64::from_bits(bits) * take as f64;
            left -= take;
            if left == 0 {
                break;
            }
        }
        Some(1000. * slow as f64 / sum)
    }
    pub fn summary(&self, now: Instant) -> Summary {
        let ms = (self.frames > 0).then(|| self.total / self.frames as f64);
        Summary {
            duration: self
                .started
                .map(|t| self.stopped.unwrap_or(now).saturating_duration_since(t))
                .unwrap_or_default(),
            frames: self.frames,
            ms,
            fps: ms.map(|n| 1000. / n),
            low: self.low(),
        }
    }
    pub fn csv(&self, now: Instant, event: &str) -> String {
        let s = self.summary(now);
        let num = |x: Option<f64>| x.map_or_else(|| "N/A".into(), |v| format!("{v:.3}"));
        let state = if self.running() {
            "running"
        } else if self.stopped.is_some() {
            "stopped"
        } else {
            "idle"
        };
        format!(
            "{event},{state},{},{},{:.3},{},{},{},{}",
            if self.started.is_some() {
                self.id.to_string()
            } else {
                "N/A".into()
            },
            self.pid.map_or_else(|| "N/A".into(), |p| p.to_string()),
            s.duration.as_secs_f64(),
            s.frames,
            num(s.fps),
            num(s.low),
            num(s.ms)
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slow_tail_and_duration() {
        let t = Instant::now();
        let mut s = Session::default();
        s.start(t);
        for _ in 0..198 {
            s.add(1, t, 10.);
        }
        s.add(1, t, 40.);
        s.add(1, t, 60.);
        s.stop(t + Duration::from_secs(4));
        s.add(1, t, 999.);
        let r = s.summary(t + Duration::from_secs(8));
        assert_eq!(r.duration.as_secs(), 4);
        assert_eq!(r.frames, 200);
        assert_eq!(r.ms, Some(10.4));
        assert_eq!(r.fps, Some(1000. / 10.4));
        assert_eq!(r.low, Some(20.));
        assert_eq!(
            s.csv(t, "stop"),
            "stop,stopped,1,1,4.000,200,96.154,20.000,10.400"
        );
        s.reset(t);
        assert_eq!(s.summary(t), Summary::default());
        assert!(!s.running());
    }
    #[test]
    fn reset_rejects_queued_samples_and_clears_tail() {
        let t = Instant::now();
        let mut s = Session::default();
        s.start(t);
        for _ in 0..4000 {
            s.add(7, t, 50.);
        }
        let next = t + Duration::from_secs(2);
        s.reset(next);
        s.add(7, t, 500.);
        for bad in [0., -1., f64::NAN, f64::INFINITY] {
            s.add(7, next, bad);
        }
        assert_eq!(s.summary(next), Summary::default());
        assert!(s.csv(next, "reset").ends_with(",0,N/A,N/A,N/A"));
        for _ in 0..99 {
            s.add(8, next, 5.);
        }
        s.add(9, next, 700.);
        assert_eq!(s.summary(next).low, None);
        s.add(8, next, 5.);
        let r = s.summary(next);
        assert_eq!(
            (r.frames, r.fps, r.low, r.ms),
            (100, Some(200.), Some(200.), Some(5.))
        );
        assert_eq!(s.id, 2);
    }
    #[test]
    fn entire_session_including_first_slow_frame() {
        let t = Instant::now();
        let mut s = Session::default();
        s.start(t);
        s.add(1, t, 320.);
        for _ in 0..3000 {
            s.add(1, t, 10.);
        }
        assert_eq!(s.summary(t).low, Some(50.));
        s.stop(t);
        s.start(t);
        assert_eq!(s.summary(t), Summary::default());
    }
}
