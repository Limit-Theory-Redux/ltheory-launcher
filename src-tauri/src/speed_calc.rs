use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// A download's throughput: the bytes received over the last `window` of wall time, from the
/// running total at each chunk. A rate per chunk would not do: chunks come in bursts
/// microseconds apart, and a mean of their rates is not the bytes a second.
pub struct SpeedCalculator {
    window: Duration,
    /// (when, bytes received by then), oldest first; the oldest is at or before the window's start
    /// once the download is older than the window.
    samples: VecDeque<(Instant, u64)>,
}

impl SpeedCalculator {
    pub fn new(window: Duration) -> Self {
        SpeedCalculator {
            window,
            samples: VecDeque::new(),
        }
    }

    /// Notes that `total` bytes have been received by `now`.
    pub fn record(&mut self, now: Instant, total: u64) {
        self.samples.push_back((now, total));
        // Keep one sample at or before the window's start, so the window is measured whole.
        while self.samples.len() > 2 && now.duration_since(self.samples[1].0) >= self.window {
            self.samples.pop_front();
        }
    }

    /// Bytes a second over the window up to the last sample; 0 until two samples are apart in time.
    pub fn bytes_per_second(&self) -> f64 {
        let (Some(&(t0, b0)), Some(&(t1, b1))) = (self.samples.front(), self.samples.back()) else {
            return 0.0;
        };
        let seconds = t1.duration_since(t0).as_secs_f64();
        if seconds <= 0.0 {
            return 0.0;
        }
        b1.saturating_sub(b0) as f64 / seconds
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MB: u64 = 1_000_000;

    #[test]
    fn a_steady_rate_reads_as_that_rate_whatever_the_chunking() {
        let start = Instant::now();
        let mut meter = SpeedCalculator::new(Duration::from_secs(3));
        let mut total = 0;
        // 10 MB/s for 5 s, in bursts: 50 chunks of 0.02 MB a microsecond apart every 0.1 s.
        for tick in 1..=50u64 {
            for chunk in 0..50u64 {
                total += MB / 50;
                meter.record(
                    start + Duration::from_millis(tick * 100) + Duration::from_micros(chunk),
                    total,
                );
            }
        }
        let speed = meter.bytes_per_second();
        assert!(
            (speed - 10.0 * MB as f64).abs() < 0.05 * MB as f64,
            "{speed}"
        );
    }

    #[test]
    fn a_stall_brings_the_speed_down_within_the_window() {
        let start = Instant::now();
        let mut meter = SpeedCalculator::new(Duration::from_secs(3));
        for tick in 1..=30u64 {
            meter.record(start + Duration::from_millis(tick * 100), tick * MB);
        }
        // Nothing more for 4 s, then one small chunk.
        meter.record(start + Duration::from_millis(7000), 30 * MB + 1000);
        assert!(
            meter.bytes_per_second() < 0.1 * MB as f64,
            "{}",
            meter.bytes_per_second()
        );
    }

    #[test]
    fn reads_zero_until_time_has_passed() {
        let mut meter = SpeedCalculator::new(Duration::from_secs(3));
        assert_eq!(meter.bytes_per_second(), 0.0);
        let now = Instant::now();
        meter.record(now, 100);
        meter.record(now, 200);
        assert_eq!(meter.bytes_per_second(), 0.0);
    }
}
