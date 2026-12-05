//! A value range with a step: validation, snapping, detents and the magnetic drag curve.

const MAX_DETENTS: usize = 128;
const MAX_TICKS: usize = 33;
const FLAT: f32 = 0.25;
const PAGE: f64 = 0.1;
const FREE_STEP: f64 = 0.01;
const MAX_DECIMALS: usize = 6;

/// Values are `f64`, JS's numbers, so a value the app gets back is exactly the one it would write.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ValueRange {
    min: f64,
    max: f64,
    step: f64,
}

pub(crate) fn decimals(x: f64) -> u32 {
    let text = x.abs().to_string();
    text.split_once('.')
        .map_or(0, |(_, d)| d.len().min(MAX_DECIMALS)) as u32
}

impl ValueRange {
    /// A valid range: a non-finite `min` is 0, a `max` below `min` is `min`, a step that is not positive is none.
    pub fn new(min: f64, max: f64, step: f64) -> Self {
        let min = if min.is_finite() { min } else { 0.0 };
        let max = if max.is_finite() && max >= min {
            max
        } else {
            min
        };
        let step = if step.is_finite() && step > 0.0 {
            step
        } else {
            0.0
        };
        Self { min, max, step }
    }

    pub fn min(&self) -> f64 {
        self.min
    }

    pub fn max(&self) -> f64 {
        self.max
    }

    pub fn clamp(&self, v: f64) -> f64 {
        if v.is_nan() {
            self.min
        } else {
            v.clamp(self.min, self.max)
        }
    }

    /// The nearest value the range takes: `min` plus whole steps, or `max`, rounded to the step's decimals.
    pub fn snap(&self, v: f64) -> f64 {
        let v = self.clamp(v);
        if self.step == 0.0 {
            return v;
        }
        let k = ((v - self.min) / self.step).floor();
        let lo = self.min + k * self.step;
        let hi = (lo + self.step).min(self.max);
        let nearest = if v - lo < hi - v { lo } else { hi };
        self.clamp(self.round(nearest))
    }

    fn round(&self, v: f64) -> f64 {
        let scale = 10f64.powi(self.decimals() as i32);
        (v * scale).round() / scale
    }

    /// The decimals values carry: the step's and `min`'s.
    pub fn decimals(&self) -> u32 {
        decimals(self.step).max(decimals(self.min))
    }

    /// The decimals a readout shows: the step's, `min`'s and `max`'s.
    pub fn display_decimals(&self) -> u32 {
        self.decimals().max(decimals(self.max))
    }

    /// Where `v` sits, from 0 at `min` to 1 at `max`.
    pub fn fraction(&self, v: f64) -> f32 {
        if self.max <= self.min {
            return 0.0;
        }
        ((self.clamp(v) - self.min) / (self.max - self.min)) as f32
    }

    pub fn value_at(&self, fraction: f32) -> f64 {
        let f = if fraction.is_nan() {
            0.0
        } else {
            fraction.clamp(0.0, 1.0)
        };
        self.min + f64::from(f) * (self.max - self.min)
    }

    pub fn key_step(&self) -> f64 {
        if self.step > 0.0 {
            self.step
        } else {
            (self.max - self.min) * FREE_STEP
        }
    }

    pub fn page_step(&self) -> f64 {
        ((self.max - self.min) * PAGE).max(self.key_step())
    }

    /// Detent fractions: each whole step from `min`, then `max` when the last step falls short.
    pub fn detents(&self) -> Vec<f32> {
        let span = self.max - self.min;
        if self.step == 0.0 || span <= 0.0 {
            return Vec::new();
        }
        let whole = (span / self.step + 1e-9).floor() as usize;
        if whole == 0 || whole >= MAX_DETENTS {
            return Vec::new();
        }
        let mut out: Vec<f32> = (0..=whole)
            .map(|k| (k as f64 * self.step / span) as f32)
            .collect();
        if span - whole as f64 * self.step > self.step * 1e-6 {
            out.push(1.0);
        }
        out
    }

    /// Where scale marks go: each detent when there are few, else every tenth.
    pub fn ticks(&self) -> Vec<f32> {
        let detents = self.detents();
        if (2..=MAX_TICKS).contains(&detents.len()) {
            detents
        } else {
            (0..=10).map(|i| i as f32 / 10.0).collect()
        }
    }

    /// Breakpoints from drag travel (`-travel..=0`, up is negative) to the fraction, flat around each detent.
    pub fn curve(&self, travel: f32) -> (Vec<f32>, Vec<f32>) {
        let detents = self.detents();
        if detents.len() < 2 {
            return (vec![-travel, 0.0], vec![1.0, 0.0]);
        }
        let gap = detents
            .windows(2)
            .map(|w| w[1] - w[0])
            .fold(f32::MAX, f32::min);
        let half = FLAT * gap / 2.0;
        let (mut xs, mut ys) = (Vec::new(), Vec::new());
        for &detent in detents.iter().rev() {
            for edge in [(detent + half).min(1.0), (detent - half).max(0.0)] {
                let x = -edge * travel;
                if xs.last().is_some_and(|&last| x <= last) {
                    continue;
                }
                xs.push(x);
                ys.push(detent);
            }
        }
        (xs, ys)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn percent() -> ValueRange {
        ValueRange::new(0.0, 100.0, 10.0)
    }

    #[test]
    fn invalid_input_becomes_a_valid_range() {
        let r = ValueRange::new(f64::NAN, -5.0, -1.0);
        assert_eq!((r.min(), r.max(), r.key_step()), (0.0, 0.0, 0.0));
        assert_eq!(r.fraction(3.0), 0.0);
    }

    #[test]
    fn maps_between_values_and_fractions() {
        assert_eq!(percent().fraction(25.0), 0.25);
        assert_eq!(percent().value_at(0.25), 25.0);
        assert_eq!(percent().fraction(-5.0), 0.0);
        assert_eq!(percent().fraction(500.0), 1.0);
        assert_eq!(percent().clamp(f64::NAN), 0.0);
    }

    #[test]
    fn snaps_to_steps_and_keeps_max_reachable() {
        assert_eq!(percent().snap(44.0), 40.0);
        assert_eq!(percent().snap(46.0), 50.0);
        assert_eq!(percent().snap(140.0), 100.0);
        let short = ValueRange::new(-60.0, 6.0, 5.0);
        assert_eq!(short.snap(6.0), 6.0);
        assert_eq!(short.snap(5.4), 5.0);
        assert_eq!(short.snap(5.6), 6.0);
        assert_eq!(ValueRange::new(0.0, 100.0, 0.0).snap(44.4), 44.4);
    }

    #[test]
    fn snapped_values_carry_the_step_decimals_only() {
        let tenths = ValueRange::new(0.0, 1.0, 0.1);
        assert_eq!(tenths.snap(0.1 + 0.2), 0.3);
        assert_eq!(ValueRange::new(0.0, 1.0, 0.05).decimals(), 2);
        assert_eq!(ValueRange::new(0.5, 10.0, 1.0).decimals(), 1);
        assert_eq!(ValueRange::new(0.0, 9.9, 1.0).display_decimals(), 1);
    }

    #[test]
    fn detents_end_on_max_when_the_last_step_is_short() {
        assert_eq!(percent().detents().len(), 11);
        let short = ValueRange::new(-60.0, 6.0, 5.0).detents();
        assert_eq!(short.len(), 15);
        assert_eq!(*short.last().unwrap(), 1.0);
        assert!(ValueRange::new(0.0, 100.0, 0.0).detents().is_empty());
        assert!(ValueRange::new(0.0, 100.0, 0.1).detents().is_empty());
    }

    #[test]
    fn keys_move_by_a_step_and_pages_by_a_tenth() {
        assert_eq!(percent().key_step(), 10.0);
        assert_eq!(ValueRange::new(0.0, 100.0, 0.0).key_step(), 1.0);
        assert_eq!(ValueRange::new(0.0, 100.0, 1.0).page_step(), 10.0);
    }

    #[test]
    fn the_curve_ascends_and_holds_each_detent() {
        let (xs, ys) = percent().curve(240.0);
        assert!(xs.windows(2).all(|w| w[0] < w[1]));
        assert_eq!(xs.len(), ys.len());
        assert_eq!((xs[0], ys[0]), (-240.0, 1.0));
        assert_eq!((*xs.last().unwrap(), *ys.last().unwrap()), (0.0, 0.0));
        assert!(
            ys.chunks(2)
                .all(|pair| pair.len() < 2 || pair[0] == pair[1])
        );
    }

    #[test]
    fn ticks_follow_detents_or_tenths() {
        assert_eq!(percent().ticks().len(), 11);
        assert_eq!(ValueRange::new(0.0, 100.0, 1.0).ticks().len(), 11);
        assert_eq!(
            ValueRange::new(0.0, 100.0, 25.0).ticks(),
            vec![0.0, 0.25, 0.5, 0.75, 1.0]
        );
    }

    #[test]
    fn a_continuous_range_is_linear() {
        let (xs, ys) = ValueRange::new(0.0, 100.0, 0.0).curve(240.0);
        assert_eq!((xs, ys), (vec![-240.0, 0.0], vec![1.0, 0.0]));
    }
}
