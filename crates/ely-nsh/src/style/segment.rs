//! Seven-segment digits whose segments light from an animated value on the UI thread.

use nsh_core::prelude::*;

use crate::headless::range::ValueRange;

const SEGMENTS: [[f32; 10]; 7] = [
    [1., 0., 1., 1., 0., 1., 1., 1., 1., 1.],
    [1., 1., 1., 1., 1., 0., 0., 1., 1., 1.],
    [1., 1., 0., 1., 1., 1., 1., 1., 1., 1.],
    [1., 0., 1., 1., 0., 1., 1., 0., 1., 1.],
    [1., 0., 1., 0., 0., 0., 1., 0., 1., 0.],
    [1., 0., 0., 0., 1., 1., 1., 0., 1., 1.],
    [0., 0., 1., 1., 1., 1., 1., 0., 1., 1.],
];
const DIGITS: [f32; 10] = [0., 1., 2., 3., 4., 5., 6., 7., 8., 9.];
const BIG: f32 = 1.0e6;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Readout {
    pub digits: u32,
    pub decimals: u32,
    pub signed: bool,
    pub height: f32,
}

impl Readout {
    /// Room for every value of `range` once rounded to its display decimals, with a sign cell when it goes negative.
    pub fn of(range: ValueRange, height: f32) -> Self {
        let decimals = range.display_decimals();
        let shown =
            (range.min().abs().max(range.max().abs()) * 10f64.powi(decimals as i32)).round();
        Readout {
            digits: (shown.max(1.0).log10().floor() as u32 + 1).max(decimals + 1),
            decimals,
            signed: range.min() < 0.0,
            height,
        }
    }

    pub fn cell(&self) -> f32 {
        (self.height / 2.0).round()
    }

    fn gap(&self) -> f32 {
        (self.height / 4.0).round()
    }

    fn thick(&self) -> f32 {
        (self.height / 10.0).max(1.5)
    }

    fn cells(&self) -> u32 {
        self.digits + u32::from(self.signed)
    }

    pub fn width(&self) -> f32 {
        let cells = self.cells() as f32;
        cells * self.cell() + (cells - 1.0) * self.gap()
    }

    /// Draws the readout of `value` at (`x`, `y`); unlit segments keep a faint trace.
    pub fn draw(
        &self,
        mut p: Painter,
        value: &AnimatedNode,
        x: f32,
        y: f32,
        lit: AdaptiveColor,
    ) -> Painter {
        let lit = super::resolve(lit);
        let unlit = lit.opacity(0.08);
        let scaled = value.mul(10f32.powi(self.decimals as i32));
        let magnitude = scaled
            .interpolate(&[-BIG, 0.0, BIG], &[BIG, 0.0, BIG])
            .add(0.5);
        let whole = magnitude.sub(&magnitude.modulo(1.0));
        let pitch = self.cell() + self.gap();
        if self.signed {
            let minus = scaled.interpolate(&[-0.5, 0.0], &[1.0, 0.0]);
            p = self.segment(p, 6, x, y, &minus, lit, unlit);
        }
        let first = x + if self.signed { pitch } else { 0.0 };
        for i in 0..self.digits {
            let place = self.digits - 1 - i;
            let power = 10f32.powi(place as i32);
            let shifted = whole.div(power);
            let digit = shifted.sub(&shifted.modulo(1.0)).modulo(10.0);
            let shown = (place > self.decimals)
                .then(|| whole.interpolate(&[power - 1.0, power], &[0.0, 1.0]));
            let cx = first + i as f32 * pitch;
            for (s, table) in SEGMENTS.iter().enumerate() {
                let base = digit.interpolate(&DIGITS, table);
                let on = match &shown {
                    Some(shown) => base.mul(shown),
                    None => base,
                };
                p = self.segment(p, s, cx, y, &on, lit, unlit);
            }
            if self.decimals > 0 && place == self.decimals {
                let t = self.thick();
                p = p.fill_color(lit).fill_rect(
                    cx + self.cell() + (self.gap() - t) / 2.0,
                    y + self.height - t,
                    t,
                    t,
                );
            }
        }
        p
    }

    #[allow(clippy::too_many_arguments)]
    fn segment(
        &self,
        p: Painter,
        index: usize,
        x: f32,
        y: f32,
        on: &AnimatedNode,
        lit: Hsla,
        unlit: Hsla,
    ) -> Painter {
        let (w, h, t) = (self.cell(), self.height, self.thick());
        let half = h / 2.0;
        let long = half - 1.5 * t;
        let rect = match index {
            0 => (x + t, y, w - 2.0 * t, t),
            1 => (x + w - t, y + t, t, long),
            2 => (x + w - t, y + half + t / 2.0, t, long),
            3 => (x + t, y + h - t, w - 2.0 * t, t),
            4 => (x, y + half + t / 2.0, t, long),
            5 => (x, y + t, t, long),
            _ => (x + t, y + half - t / 2.0, w - 2.0 * t, t),
        };
        p.fill_style(&on.interpolate_colors(&[0.0, 1.0], &[unlit, lit]))
            .fill_rect(rect.0, rect.1, rect.2, rect.3)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_digit_lights_its_segments() {
        let lit: Vec<usize> = (0..10)
            .map(|d| SEGMENTS.iter().filter(|s| s[d] == 1.0).count())
            .collect();
        assert_eq!(lit, vec![6, 2, 5, 5, 4, 5, 6, 3, 7, 6]);
    }

    fn shape(min: f64, max: f64, step: f64) -> (u32, u32, bool) {
        let r = Readout::of(ValueRange::new(min, max, step), 16.0);
        (r.digits, r.decimals, r.signed)
    }

    #[test]
    fn readouts_fit_their_range() {
        assert_eq!(shape(0.0, 127.0, 1.0), (3, 0, false));
        assert_eq!(shape(-1.0, 1.0, 0.01), (3, 2, true));
        assert_eq!(shape(-60.0, 12.0, 1.0), (2, 0, true));
    }

    #[test]
    fn readouts_keep_room_for_a_carry() {
        assert_eq!(shape(0.0, 9.9, 1.0), (2, 1, false));
        assert_eq!(shape(0.0, 99.95, 0.1), (4, 2, false));
        assert_eq!(shape(0.0, 9.6, 0.5), (2, 1, false));
    }

    #[test]
    fn widths_follow_cells_and_gaps() {
        let r = Readout {
            digits: 3,
            decimals: 0,
            signed: false,
            height: 16.0,
        };
        assert_eq!(r.width(), 3.0 * 8.0 + 2.0 * 4.0);
        let s = Readout { signed: true, ..r };
        assert_eq!(s.width(), 4.0 * 8.0 + 3.0 * 4.0);
    }
}
