//! The data side of the charts: checks that the values fit their categories, numbers as the charts print them, and what screen readers hear for a row.

use crate::copy;

/// A number as charts print it: thousands grouped, two decimals at 1 and above, three significant digits below 1, no trailing zeros, a true minus sign; exact at any size.
pub fn number(v: f64) -> String {
    let a = v.abs();
    let decimals = if a >= 1.0 || a == 0.0 {
        2
    } else {
        (2 - a.log10().floor() as i32).clamp(2, 15) as usize
    };
    let text = format!("{a:.decimals$}");
    let (whole, fraction) = text.split_once('.').unwrap_or((&text, ""));
    let fraction = fraction.trim_end_matches('0');
    let mut grouped = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(c);
    }
    let negative = v < 0.0 && (whole != "0" || !fraction.is_empty());
    let point = if fraction.is_empty() { "" } else { "." };
    format!(
        "{}{grouped}{point}{fraction}",
        if negative { "−" } else { "" }
    )
}

/// A number on an axis: as [`number`] below a million; above, three significant digits with K, M, B or T, then a power of ten, so a label stays at most seven characters.
pub fn tick(v: f64) -> String {
    let a = v.abs();
    if a < 1e6 {
        return number(v);
    }
    let sign = if v < 0.0 { "−" } else { "" };
    let short = |x: f64| {
        let digits = 2 - x.log10().floor().clamp(0.0, 2.0) as usize;
        let t = format!("{x:.digits$}");
        match t.contains('.') {
            true => t.trim_end_matches('0').trim_end_matches('.').to_string(),
            false => t,
        }
    };
    for (scale, suffix) in [(1e12, "T"), (1e9, "B"), (1e6, "M")] {
        if a >= scale && a / scale < 999.5 {
            return format!("{sign}{}{suffix}", short(a / scale));
        }
    }
    let exp = a.log10().floor() as i32;
    let m = a / 10f64.powi(exp);
    format!(
        "{sign}{}e{exp}",
        short(m)
            .chars()
            .take(3)
            .collect::<String>()
            .trim_end_matches('.')
    )
}

/// How a plot lays out what a finger can pick: rows along x, bands, a grid of bands, pie slices, radar spokes, tiles or points on known domains.
#[derive(Debug, Clone, PartialEq)]
pub enum Layout {
    /// `n` rows evenly from the left edge to the right one.
    Points(usize),
    /// `n` bands across.
    Bands(usize),
    /// Rows of bands from the top down, columns across; cells row by row.
    Grid {
        /// How many rows.
        rows: usize,
        /// How many columns.
        columns: usize,
    },
    /// Slices of these values from 12 o'clock clockwise, zeros taking no angle, on a ring between `inner` and `outer`, shares of half the plot's shorter side.
    Slices {
        /// Each slice's value.
        values: Vec<f64>,
        /// The ring's inner radius.
        inner: f32,
        /// The ring's outer radius.
        outer: f32,
    },
    /// Treemap tiles of these values, largest first, squarified at the golden ratio; zeros take no tile.
    Tiles(Vec<f64>),
    /// `n` spokes from 12 o'clock clockwise.
    Spokes(usize),
    /// Points on x and y domains, the y one from the bottom up.
    Scatter {
        /// Each point's x and y.
        points: Vec<(f64, f64)>,
        /// The x domain.
        x: [f64; 2],
        /// The y domain.
        y: [f64; 2],
    },
}

/// A [`Layout`] placed in a plot of known size, ready to pick under a finger without allocating.
#[derive(Debug, Clone, PartialEq)]
pub struct Picker {
    shape: Shape,
    w: f32,
    h: f32,
}

#[derive(Debug, Clone, PartialEq)]
enum Shape {
    Points(usize),
    Bands(usize),
    Grid(usize, usize),
    /// Each slice's end as a share of the turn, zeros kept for their index; the ring's radii in points.
    Slices(Vec<f32>, f32, f32),
    /// Each tile's box and the row it shows.
    Tiles(Vec<([f32; 4], usize)>),
    Spokes(usize),
    /// Each point where it is drawn.
    Scatter(Vec<(f32, f32)>),
}

impl Picker {
    /// `layout` in a plot of `w` by `h` points.
    pub fn new(layout: &Layout, w: f32, h: f32) -> Self {
        let shape = match layout {
            Layout::Points(n) => Shape::Points(*n),
            Layout::Bands(n) => Shape::Bands(*n),
            Layout::Grid { rows, columns } => Shape::Grid(*rows, *columns),
            Layout::Spokes(n) => Shape::Spokes(*n),
            Layout::Slices {
                values,
                inner,
                outer,
            } => {
                let values = shares(values);
                let total: f64 = values.iter().filter(|v| **v > 0.0).sum();
                let mut at = 0.0;
                let ends = values
                    .iter()
                    .map(|v| {
                        if total > 0.0 && *v > 0.0 {
                            at += v / total;
                        }
                        at as f32
                    })
                    .collect();
                let half = w.min(h) / 2.0;
                Shape::Slices(ends, inner * half, outer * half)
            }
            Layout::Tiles(values) => {
                let values = shares(values);
                let mut order: Vec<usize> =
                    (0..values.len()).filter(|&i| values[i] > 0.0).collect();
                order.sort_by(|&a, &b| values[b].total_cmp(&values[a]));
                let sorted: Vec<f64> = order.iter().map(|&i| values[i]).collect();
                let tiles = squarify(&sorted, [0.0, 0.0, w, h], std::f64::consts::GOLDEN_RATIO);
                Shape::Tiles(tiles.into_iter().zip(order).collect())
            }
            Layout::Scatter { points, x, y } => {
                let place = |v: f64, [lo, hi]: [f64; 2]| {
                    if hi > lo {
                        ((v - lo) / (hi - lo)) as f32
                    } else {
                        0.5
                    }
                };
                Shape::Scatter(
                    points
                        .iter()
                        .map(|(px, py)| (place(*px, *x) * w, h - place(*py, *y) * h))
                        .collect(),
                )
            }
        };
        Picker { shape, w, h }
    }

    /// Whether row `i` is drawn: in range, and for slices and tiles above zero.
    pub fn shows(&self, i: usize) -> bool {
        match &self.shape {
            Shape::Points(n) | Shape::Bands(n) | Shape::Spokes(n) => i < *n,
            Shape::Grid(r, c) => i < r * c,
            Shape::Slices(ends, ..) => {
                let before = if i == 0 {
                    0.0
                } else {
                    ends.get(i - 1).copied().unwrap_or(1.0)
                };
                ends.get(i).is_some_and(|end| *end > before)
            }
            Shape::Tiles(tiles) => tiles.iter().any(|(_, row)| *row == i),
            Shape::Scatter(points) => i < points.len(),
        }
    }

    /// What a finger at `x`, `y` picks; none outside the plot, in a donut's hole or past a pie's edge.
    pub fn pick(&self, x: f32, y: f32) -> Option<u32> {
        use std::f32::consts::{FRAC_PI_2, TAU};
        let (w, h) = (self.w, self.h);
        if w <= 0.0 || h <= 0.0 || !(0.0..=w).contains(&x) || !(0.0..=h).contains(&y) {
            return None;
        }
        let across = |n: usize, at: f32, extent: f32| {
            ((at / extent * n as f32) as usize).min(n.saturating_sub(1))
        };
        let (dx, dy) = (x - w / 2.0, y - h / 2.0);
        let turn = (dy.atan2(dx) + FRAC_PI_2).rem_euclid(TAU) / TAU;
        let found = match &self.shape {
            Shape::Points(0) | Shape::Bands(0) | Shape::Spokes(0) => return None,
            Shape::Points(1) => 0,
            Shape::Points(n) => (x / w * (*n - 1) as f32).round() as usize,
            Shape::Bands(n) => across(*n, x, w),
            Shape::Grid(rows, columns) if *rows > 0 && *columns > 0 => {
                across(*rows, y, h) * columns + across(*columns, x, w)
            }
            Shape::Grid(..) => return None,
            Shape::Tiles(tiles) => {
                tiles
                    .iter()
                    .find(|(t, _)| (t[0]..=t[2]).contains(&x) && (t[1]..=t[3]).contains(&y))?
                    .1
            }
            Shape::Slices(ends, inner, outer) => {
                let r = dx.hypot(dy);
                if r < *inner || r > *outer {
                    return None;
                }
                let mut start = 0.0;
                ends.iter().position(|end| {
                    let hit = *end > start && turn < *end;
                    start = *end;
                    hit
                })?
            }
            Shape::Spokes(n) => (turn * *n as f32).round() as usize % n,
            Shape::Scatter(points) => {
                points
                    .iter()
                    .enumerate()
                    .map(|(i, (sx, sy))| (i, (sx - x).powi(2) + (sy - y).powi(2)))
                    .min_by(|a, b| a.1.total_cmp(&b.1))?
                    .0
            }
        };
        Some(found as u32)
    }
}

/// d3's `treemapSquarify` as NSH's treemap lays it out (`nsh-base` `plot/treemap/layout.rs`, private there): the box cut into a tile per value, in order, near `ratio`.
pub fn squarify(values: &[f64], area: [f32; 4], ratio: f64) -> Vec<[f32; 4]> {
    let n = values.len();
    let [mut x0, mut y0, x1, y1] = area.map(f64::from);
    let mut out = vec![[area[0], area[1], area[0], area[1]]; n];
    let unit = values.iter().copied().fold(0.0, f64::max);
    if n == 0 || unit <= 0.0 || x1 <= x0 || y1 <= y0 {
        return out;
    }
    let value = |i: usize| values[i] / unit;
    let ratio = ratio.max(1.0);
    let mut remaining: f64 = (0..n).map(value).sum();
    let (mut i0, mut i1) = (0, 0);
    while i0 < n {
        let (dx, dy) = (x1 - x0, y1 - y0);
        let mut sum = value(i1);
        i1 += 1;
        let (mut min, mut max) = (sum, sum);
        let alpha = (dy / dx).max(dx / dy) / (remaining * ratio);
        let mut beta = sum * sum * alpha;
        let mut min_ratio = (max / beta).max(beta / min);
        while i1 < n {
            let v = value(i1);
            sum += v;
            min = min.min(v);
            max = max.max(v);
            beta = sum * sum * alpha;
            let new_ratio = (max / beta).max(beta / min);
            if new_ratio > min_ratio {
                sum -= v;
                break;
            }
            min_ratio = new_ratio;
            i1 += 1;
        }
        let last = i1 >= n;
        let share = if last { 1.0 } else { sum / remaining };
        if dx < dy {
            let ry1 = if last { y1 } else { y0 + dy * share };
            let mut x = x0;
            for (i, tile) in out.iter_mut().enumerate().take(i1).skip(i0) {
                let nx = if i + 1 == i1 {
                    x1
                } else {
                    x + dx * value(i) / sum
                };
                *tile = [x as f32, y0 as f32, nx as f32, ry1 as f32];
                x = nx;
            }
            y0 = ry1;
        } else {
            let rx1 = if last { x1 } else { x0 + dx * share };
            let mut y = y0;
            for (i, tile) in out.iter_mut().enumerate().take(i1).skip(i0) {
                let ny = if i + 1 == i1 {
                    y1
                } else {
                    y + dy * value(i) / sum
                };
                *tile = [x0 as f32, y as f32, rx1 as f32, ny as f32];
                y = ny;
            }
            x0 = rx1;
        }
        remaining -= sum;
        i0 = i1;
    }
    out
}

/// d3's nice ticks for `extent`: about `n` values 1, 2 or 5 times a power of ten, the extent widened out to whole steps; an extent too wide to step keeps its ends.
pub fn nice([lo, hi]: [f64; 2], n: usize) -> ([f64; 2], Vec<f64>) {
    let raw = (hi - lo) / n.max(1) as f64;
    if !(raw.is_finite() && raw > 0.0) {
        return ([lo, hi], vec![lo, hi]);
    }
    let unit = 10f64.powf(raw.log10().floor());
    let step = [1.0, 2.0, 5.0, 10.0]
        .into_iter()
        .map(|m| m * unit)
        .find(|s| *s >= raw)
        .unwrap_or(10.0 * unit);
    let (a, b) = ((lo / step).floor(), (hi / step).ceil());
    if !(a * step).is_finite() || !(b * step).is_finite() || b - a > 100.0 {
        return ([lo, hi], vec![lo, hi]);
    }
    let ticks = (0..=(b - a) as i64)
        .map(|k| (a + k as f64) * step)
        .collect();
    ([a * step, b * step], ticks)
}

/// The most characters a y label keeps; a longer name ends in an ellipsis.
pub const LABEL_CHARS: usize = 16;

/// `name` cut to [`LABEL_CHARS`], an ellipsis in place of the rest.
pub fn clip(name: &str) -> String {
    match name.char_indices().nth(LABEL_CHARS - 1) {
        Some((i, _)) if name.chars().count() > LABEL_CHARS => format!("{}…", &name[..i]),
        _ => name.to_string(),
    }
}

/// The room left of a plot for its y labels: the widest of `labels` as drawn ([`clip`]) in 10pt mono (6pt a character, 12pt a wide one) and an 8pt gap, on the 4pt grid.
pub fn label_room<S: AsRef<str>>(labels: impl IntoIterator<Item = S>) -> f32 {
    let wide = |c: char| matches!(c as u32, 0x1100..=0x115F | 0x2E80..=0xA4CF | 0xAC00..=0xD7A3 | 0xF900..=0xFAFF | 0xFE30..=0xFE4F | 0xFF00..=0xFF60 | 0xFFE0..=0xFFE6);
    let widest = labels
        .into_iter()
        .map(|l| {
            clip(l.as_ref())
                .chars()
                .map(|c| if wide(c) { 2 } else { 1 })
                .sum::<usize>()
        })
        .max()
        .unwrap_or(0);
    ((widest as f32 * 6.0 + 8.0) / 4.0).ceil() * 4.0
}

/// Whether `lo` and `hi` are too close for f64 to keep apart in a domain or its labels.
pub fn meet(lo: f64, hi: f64) -> bool {
    hi - lo <= lo.abs().max(hi.abs()) * 1e-9
}

/// How far a domain reaches either way of `v` when its ends meet: one, or a millionth of `v` where one would be absorbed.
pub fn reach(v: f64) -> f64 {
    (v.abs() * 1e-6).max(1.0)
}

/// The smallest and largest of `values`, widened by [`reach`] either way when they [`meet`].
pub fn extent<'a>(values: impl IntoIterator<Item = &'a f64>) -> [f64; 2] {
    let [lo, hi] = values
        .into_iter()
        .fold([f64::INFINITY, f64::NEG_INFINITY], |[lo, hi], v| {
            [lo.min(*v), hi.max(*v)]
        });
    if !lo.is_finite() {
        return [0.0, 1.0];
    }
    if meet(lo, hi) {
        let mid = lo / 2.0 + hi / 2.0;
        return [mid - reach(mid), mid + reach(mid)];
    }
    [lo, hi]
}

/// A share of a whole as a percent with one decimal at most.
/// `values` over their largest positive one, so totals and angles stay finite for values near the top of f64.
pub fn shares(values: &[f64]) -> Vec<f64> {
    let top = values
        .iter()
        .copied()
        .filter(|v| *v > 0.0)
        .fold(0.0, f64::max);
    if top > 0.0 {
        values.iter().map(|v| v / top).collect()
    } else {
        values.to_vec()
    }
}

/// Item `i`'s share of the positive total of `values`, as [`percent`] prints it.
pub fn share_of(values: &[f64], i: usize) -> String {
    let s = shares(values);
    let total: f64 = s.iter().filter(|v| **v > 0.0).sum();
    percent(s.get(i).copied().unwrap_or(0.0), total)
}

pub fn percent(part: f64, whole: f64) -> String {
    if whole <= 0.0 {
        return "0%".into();
    }
    let p = (part / whole * 1000.0).round() / 10.0;
    if p.fract() == 0.0 {
        format!("{}%", p as i64)
    } else {
        format!("{p:.1}%")
    }
}

/// The largest magnitude a chart draws, so sums and spans of its values stay finite (A69).
pub const MAGNITUDE: f64 = 1e150;

/// Why `values` cannot be drawn: some not finite, or beyond ±[`MAGNITUDE`]; none when every one can.
pub fn invalid<'a>(values: impl IntoIterator<Item = &'a f64>) -> Option<String> {
    let (mut wild, mut huge) = (0usize, 0usize);
    for v in values {
        if !v.is_finite() {
            wild += 1;
        } else if v.abs() > MAGNITUDE {
            huge += 1;
        }
    }
    if wild > 0 {
        Some(copy::CHART_NOT_NUMBER.replace("{n}", &wild.to_string()))
    } else if huge > 0 {
        Some(
            copy::CHART_OUT_OF_RANGE
                .replace("{n}", &huge.to_string())
                .replace("{max}", &format!("{MAGNITUDE:e}")),
        )
    } else {
        None
    }
}

/// Why `series` (name, values) cannot be drawn over `categories` of them: a series of another length, or values a chart cannot draw ([`invalid`]).
pub fn check(categories: usize, series: &[(&str, &[f64])]) -> Result<(), String> {
    if let Some((name, values)) = series.iter().find(|(_, v)| v.len() != categories) {
        return Err(copy::CHART_MISMATCH
            .replace("{series}", name)
            .replace("{n}", &values.len().to_string())
            .replace("{m}", &categories.to_string()));
    }
    match invalid(series.iter().flat_map(|(_, v)| v.iter())) {
        Some(why) => Err(why),
        None => Ok(()),
    }
}

/// What screen readers hear for row `index`: its category and each series' value.
pub fn row(category: &str, series: &[(&str, &[f64])], index: usize) -> String {
    let points: Vec<String> = series
        .iter()
        .filter_map(|(name, values)| {
            values.get(index).map(|v| {
                copy::CHART_POINT
                    .replace("{series}", name)
                    .replace("{value}", &number(*v))
            })
        })
        .collect();
    copy::CHART_ROW
        .replace("{category}", category)
        .replace("{points}", &points.join(", "))
}

/// The smallest and largest of `values`, widened to include zero, so bars and areas start at their base.
pub fn extent_with_zero<'a>(values: impl IntoIterator<Item = &'a f64>) -> [f64; 2] {
    values
        .into_iter()
        .fold([0.0_f64, 0.0_f64], |[lo, hi], v| [lo.min(*v), hi.max(*v)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_at_the_bound_draw_and_past_it_are_refused() {
        assert_eq!(invalid(&[MAGNITUDE, -MAGNITUDE, 0.0]), None);
        let past = invalid(&[MAGNITUDE * 2.0, 1.0]).unwrap();
        assert!(past.contains('1'));
        assert!(
            invalid(&[f64::NAN, MAGNITUDE * 2.0])
                .unwrap()
                .starts_with("Values that are not numbers")
        );
        let sum: f64 = std::iter::repeat_n(MAGNITUDE, 1_000_000).sum();
        assert!(sum.is_finite());
    }

    #[test]
    fn every_domain_has_finite_ends_that_stay_apart() {
        let up = f64::from_bits(MAGNITUDE.to_bits() + 1);
        for values in [
            vec![MAGNITUDE, MAGNITUDE],
            vec![MAGNITUDE, up],
            vec![-MAGNITUDE, MAGNITUDE],
            vec![5.0, 5.0],
            vec![0.0, 0.0],
        ] {
            let [lo, hi] = extent(&values);
            assert!(
                lo.is_finite() && hi.is_finite() && (hi - lo).is_finite(),
                "{values:?}"
            );
            assert!(!meet(lo, hi), "{values:?} gave {lo}..{hi}");
            assert!(values.iter().all(|v| (lo..=hi).contains(v)));
        }
        assert_eq!(extent(&[5.0, 5.0]), [4.0, 6.0]);
    }

    #[test]
    fn numbers_group_thousands_and_trim_decimals() {
        assert_eq!(number(1820.0), "1,820");
        assert_eq!(number(1234567.5), "1,234,567.5");
        assert_eq!(number(0.25), "0.25");
        assert_eq!(number(-2.0), "−2");
        assert_eq!(number(999.999), "1,000");
        assert_eq!(number(12.05), "12.05");
        assert_eq!(number(-0.001), "−0.001");
        assert_eq!(number(0.0012345), "0.00123");
        assert_eq!(number(0.004), "0.004");
        assert_eq!(number(0.5), "0.5");
        assert!(number(18446744073709551617.0).starts_with("18,446,744,073,709,551,616"));
        let huge = number(2e250);
        assert_eq!(huge.chars().filter(char::is_ascii_digit).count(), 251);
    }

    #[test]
    fn ticks_stay_short_at_any_size() {
        assert_eq!(tick(950_000.0), "950,000");
        assert_eq!(tick(1_250_000.0), "1.25M");
        assert_eq!(tick(-42_000_000.0), "−42M");
        assert_eq!(tick(3.0e9), "3B");
        assert_eq!(tick(999.4e12), "999T");
        assert_eq!(tick(1.0e15), "1e15");
        assert_eq!(tick(2.5e250), "2.5e250");
        for v in [1.0e6, 7.77e8, 1.0e15, 9.99e99, 1.0e300] {
            assert!(tick(v).chars().count() <= 7, "{}", tick(v));
        }
    }

    #[test]
    fn a_finger_picks_what_is_under_it() {
        let at = |l: &Layout, x: f32, y: f32| Picker::new(l, 400.0, 100.0).pick(x, y);
        assert_eq!(at(&Layout::Points(5), 0.0, 10.0), Some(0));
        assert_eq!(at(&Layout::Points(5), 160.0, 10.0), Some(2));
        assert_eq!(at(&Layout::Bands(4), 399.0, 10.0), Some(3));
        assert_eq!(
            at(
                &Layout::Grid {
                    rows: 2,
                    columns: 3
                },
                390.0,
                90.0
            ),
            Some(5)
        );
        assert_eq!(at(&Layout::Bands(4), -1.0, 10.0), None);
        let square = |l: &Layout, x: f32, y: f32| Picker::new(l, 100.0, 100.0).pick(x, y);
        let pie = Layout::Slices {
            values: vec![1.0, 0.0, 1.0],
            inner: 0.0,
            outer: 1.0,
        };
        assert_eq!(square(&pie, 60.0, 10.0), Some(0));
        assert_eq!(square(&pie, 40.0, 90.0), Some(2));
        assert_eq!(square(&pie, 2.0, 2.0), None, "past the pie's edge");
        let donut = Layout::Slices {
            values: vec![1.0, 1.0],
            inner: 0.5,
            outer: 1.0,
        };
        assert_eq!(square(&donut, 50.0, 50.0), None, "in the hole");
        assert_eq!(square(&donut, 60.0, 5.0), Some(0));
        let p = Picker::new(&donut, 100.0, 100.0);
        assert!(p.shows(1) && !p.shows(2));
        let zero = Picker::new(
            &Layout::Slices {
                values: vec![0.0, 1.0],
                inner: 0.0,
                outer: 1.0,
            },
            100.0,
            100.0,
        );
        assert!(!zero.shows(0) && zero.shows(1), "a zero slice is not drawn");
        assert_eq!(square(&Layout::Spokes(4), 95.0, 50.0), Some(1));
        let s = Layout::Scatter {
            points: vec![(0.0, 0.0), (10.0, 10.0)],
            x: [0.0, 10.0],
            y: [0.0, 10.0],
        };
        assert_eq!(square(&s, 90.0, 10.0), Some(1));
    }

    #[test]
    fn label_room_fits_the_widest_label() {
        assert_eq!(label_room(["1", "1,820"]), 40.0);
        assert_eq!(label_room(["x".repeat(58)]), 104.0);
        assert_eq!(label_room(["鼓组"]), 32.0);
        assert_eq!(clip(&"x".repeat(20)).chars().count(), 16);
    }

    #[test]
    fn nice_ticks_step_in_ones_twos_and_fives() {
        assert_eq!(
            nice([0.0, 1.0], 5),
            (
                [0.0, 1.0],
                vec![0.0, 0.2, 0.4, 0.6000000000000001, 0.8, 1.0]
            )
        );
        assert_eq!(nice([2.0, 10.0], 5).0, [2.0, 10.0]);
        assert_eq!(
            nice([3.0, 97.0], 5),
            ([0.0, 100.0], vec![0.0, 20.0, 40.0, 60.0, 80.0, 100.0])
        );
        assert_eq!(nice([0.001, 0.004], 5).0, [0.001, 0.004]);
        assert_eq!(nice([-1e308, 1e308], 5).0, [-1e308, 1e308]);
    }

    #[test]
    fn shares_of_huge_values_stay_finite() {
        assert_eq!(shares(&[1e308, 1e308, 0.0]), vec![1.0, 1.0, 0.0]);
        assert_eq!(share_of(&[1e308, 1e308], 0), "50%");
    }

    #[test]
    fn percents_keep_one_decimal() {
        assert_eq!(percent(1.0, 4.0), "25%");
        assert_eq!(percent(1.0, 3.0), "33.3%");
        assert_eq!(percent(1.0, 0.0), "0%");
    }

    #[test]
    fn a_series_of_another_length_or_a_gap_is_an_error() {
        let a = [1.0, 2.0];
        let b = [1.0];
        let c = [1.0, f64::NAN];
        assert!(check(2, &[("A", &a)]).is_ok());
        assert!(check(2, &[("A", &a), ("B", &b)]).is_err());
        assert!(check(2, &[("C", &c)]).is_err());
    }

    #[test]
    fn a_row_reads_its_category_and_every_series() {
        let a = [1820.0, 2140.0];
        let b = [1640.0, 2000.0];
        let spoken = row("Tue", &[("This week", &a), ("Last week", &b)], 1);
        assert!(spoken.contains("Tue") && spoken.contains("2,140") && spoken.contains("2,000"));
    }

    #[test]
    fn the_extent_holds_zero() {
        assert_eq!(extent_with_zero(&[3.0, 5.0]), [0.0, 5.0]);
        assert_eq!(extent_with_zero(&[-2.0, 5.0]), [-2.0, 5.0]);
    }
}
