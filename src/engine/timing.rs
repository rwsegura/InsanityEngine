use std::time::{Duration, Instant};

const FIXED_HZ: u64 = 60;
pub const FIXED_DELTA_SECONDS: f32 = 1.0 / FIXED_HZ as f32;
const MAX_CATCH_UP: Duration = Duration::from_millis(250);

#[derive(Default)]
pub struct FrameClock {
    last_frame: Option<Instant>,
    // Billionths of a step avoid rounding 1/60 second to whole nanoseconds.
    remainder: u64,
}

impl FrameClock {
    pub fn tick(&mut self, now: Instant) -> (f32, u64) {
        let Some(last) = self.last_frame.replace(now) else {
            return (0.0, 0);
        };
        let elapsed = now.duration_since(last);
        self.remainder += elapsed.min(MAX_CATCH_UP).as_nanos() as u64 * FIXED_HZ;
        let steps = self.remainder / 1_000_000_000;
        self.remainder %= 1_000_000_000;
        (elapsed.as_secs_f32(), steps)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carries_partial_steps_across_fast_and_slow_frames() {
        let mut clock = FrameClock::default();
        let start = Instant::now();
        assert_eq!(clock.tick(start), (0.0, 0));
        assert_eq!(clock.tick(start + Duration::from_millis(10)), (0.01, 0));
        assert_eq!(clock.tick(start + Duration::from_millis(50)), (0.04, 3));
        assert_eq!(clock.tick(start + Duration::from_millis(60)), (0.01, 0));
    }

    #[test]
    fn fixed_rate_is_independent_of_frame_rate() {
        for fps in [30, 60, 144] {
            let mut clock = FrameClock::default();
            let start = Instant::now();
            let steps: u64 = (0..=fps)
                .map(|i| {
                    clock
                        .tick(start + Duration::from_secs_f64(i as f64 / fps as f64))
                        .1
                })
                .sum();
            assert_eq!(steps, FIXED_HZ);
        }
    }

    #[test]
    fn stalls_limit_catch_up_without_changing_frame_delta() {
        let mut clock = FrameClock::default();
        let start = Instant::now();
        clock.tick(start);
        assert_eq!(clock.tick(start + Duration::from_secs(2)), (2.0, 15));
        assert_eq!(clock.tick(start + Duration::from_millis(2001)).1, 0);
    }
}
