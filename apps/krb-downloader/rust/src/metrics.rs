//! Rolling speed samples for the desktop speed graph.
//!
//! Ports of the Python `engine/metrics.py` (`SpeedHistory`) and
//! `engine/speed.py` (`SpeedMeter`, an EMA over a short window). Clocks are
//! injected by the caller so behaviour is deterministic in tests.

use std::time::Instant;

/// One speed observation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpeedPoint {
    pub at: Instant,
    pub bytes_per_second: f64,
}

/// Rolling buffer of speed samples trimmed to a trailing time window.
#[derive(Debug, Clone)]
pub struct SpeedHistory {
    window_seconds: f64,
    points: std::collections::VecDeque<SpeedPoint>,
}

impl Default for SpeedHistory {
    fn default() -> Self {
        Self::new(60.0)
    }
}

impl SpeedHistory {
    pub fn new(window_seconds: f64) -> Self {
        assert!(window_seconds > 0.0, "window_seconds must be positive");
        Self {
            window_seconds,
            points: std::collections::VecDeque::new(),
        }
    }

    /// Record a sample. Timestamps must be monotonic non-decreasing;
    /// negative speeds are rejected by clamping to zero to keep the graph
    /// total-order safe (the Python version raises instead — the GUI treats
    /// samples as untrusted display data and must never panic).
    #[allow(clippy::should_implement_trait)]
    pub fn add(&mut self, bytes_per_second: f64, at: Instant) {
        if matches!(self.points.back(), Some(last) if at < last.at) {
            return;
        }
        self.points.push_back(SpeedPoint {
            at,
            bytes_per_second: if bytes_per_second.is_finite() && bytes_per_second > 0.0 {
                bytes_per_second
            } else {
                0.0
            },
        });
        self.trim(at);
    }

    fn trim(&mut self, now: Instant) {
        while let Some(front) = self.points.front() {
            if now.duration_since(front.at).as_secs_f64() > self.window_seconds {
                self.points.pop_front();
            } else {
                break;
            }
        }
    }

    /// Samples inside the window ending at `now`.
    pub fn snapshot(&mut self, now: Instant) -> Vec<SpeedPoint> {
        self.trim(now);
        self.points.iter().copied().collect()
    }

    pub fn peak(&mut self, now: Instant) -> f64 {
        self.snapshot(now)
            .iter()
            .map(|point| point.bytes_per_second)
            .fold(0.0, f64::max)
    }

    pub fn len(&self) -> usize {
        self.points.len()
    }

    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    pub fn clear(&mut self) {
        self.points.clear();
    }
}

/// Exponentially-smoothed speed meter with an ETA helper, ported from the
/// Python `SpeedMeter` (3-second window, EMA alpha 0.35 by default).
#[derive(Debug, Clone)]
pub struct SpeedMeter {
    window_seconds: f64,
    ema_alpha: f64,
    samples: std::collections::VecDeque<(Instant, u64)>,
    smoothed: f64,
    last_bytes: Option<u64>,
    last_at: Option<Instant>,
}

impl Default for SpeedMeter {
    fn default() -> Self {
        Self::new(3.0, 0.35)
    }
}

impl SpeedMeter {
    pub fn new(window_seconds: f64, ema_alpha: f64) -> Self {
        Self {
            window_seconds,
            ema_alpha: ema_alpha.clamp(0.0, 1.0),
            samples: std::collections::VecDeque::new(),
            smoothed: 0.0,
            last_bytes: None,
            last_at: None,
        }
    }

    /// Feed a cumulative byte counter reading.
    #[allow(clippy::should_implement_trait)]
    pub fn add(&mut self, received_bytes: u64, at: Instant) {
        if let (Some(previous_bytes), Some(previous_at)) = (self.last_bytes, self.last_at) {
            let elapsed = at.duration_since(previous_at).as_secs_f64();
            if elapsed > 0.0 && received_bytes >= previous_bytes {
                let instant_speed = (received_bytes - previous_bytes) as f64 / elapsed;
                self.smoothed = if self.samples.is_empty() {
                    instant_speed
                } else {
                    self.smoothed * (1.0 - self.ema_alpha) + instant_speed * self.ema_alpha
                };
            }
        }
        self.last_bytes = Some(received_bytes);
        self.last_at = Some(at);
        self.samples.push_back((at, received_bytes));
        while let Some(front) = self.samples.front() {
            if at.duration_since(front.0).as_secs_f64() > self.window_seconds {
                self.samples.pop_front();
            } else {
                break;
            }
        }
    }

    /// Smoothed bytes/second (0 until two readings have been seen).
    pub fn speed(&self) -> f64 {
        self.smoothed
    }

    /// ETA in seconds for `remaining_bytes` at the smoothed speed.
    pub fn eta_seconds(&self, remaining_bytes: Option<u64>) -> Option<u64> {
        let remaining = remaining_bytes?;
        (self.smoothed > 1.0)
            .then(|| (remaining as f64 / self.smoothed).ceil() as u64)
    }

    pub fn reset(&mut self) {
        self.samples.clear();
        self.smoothed = 0.0;
        self.last_bytes = None;
        self.last_at = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn history_trims_to_window_and_reports_peak() {
        let start = Instant::now();
        let mut history = SpeedHistory::new(60.0);
        history.add(100.0, start);
        history.add(900.0, start + Duration::from_secs(30));
        history.add(200.0, start + Duration::from_secs(61));
        let points = history.snapshot(start + Duration::from_secs(61));
        assert_eq!(points.len(), 2);
        assert_eq!(points[0].bytes_per_second, 900.0);
        assert_eq!(history.peak(start + Duration::from_secs(61)), 900.0);
    }

    #[test]
    fn history_ignores_non_monotonic_and_negative_samples() {
        let start = Instant::now();
        let mut history = SpeedHistory::default();
        history.add(-5.0, start);
        history.add(10.0, start - Duration::from_secs(1));
        history.add(f64::NAN, start + Duration::from_secs(1));
        let points = history.snapshot(start + Duration::from_secs(1));
        assert_eq!(points.len(), 2);
        assert_eq!(points[0].bytes_per_second, 0.0);
        assert_eq!(points[1].bytes_per_second, 0.0);
    }

    #[test]
    fn speed_meter_smooths_and_estimates_eta() {
        let start = Instant::now();
        let mut meter = SpeedMeter::default();
        meter.add(0, start);
        assert_eq!(meter.speed(), 0.0);
        meter.add(1_000_000, start + Duration::from_secs(1)); // 1 MB/s instant
        assert!((meter.speed() - 1_000_000.0).abs() < 1.0);
        meter.add(1_500_000, start + Duration::from_secs(2)); // 0.5 MB/s instant
        // EMA: 1_000_000 * 0.65 + 500_000 * 0.35 = 825_000
        assert!((meter.speed() - 825_000.0).abs() < 1.0);
        assert_eq!(meter.eta_seconds(Some(825_000)), Some(1));
        assert_eq!(meter.eta_seconds(None), None);
    }
}
