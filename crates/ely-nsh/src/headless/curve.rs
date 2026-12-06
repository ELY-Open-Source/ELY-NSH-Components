//! Curves: breakpoints as fractions, x ascending, ends pinned to x 0 and 1, y from 0 at the bottom to 1 at the top.

/// The least x gap between neighbours, as a fraction.
pub const GAP: f32 = 0.01;

/// The x range point `i` of `xs` may take: the ends stay put, the rest stay between their neighbours.
pub fn x_range(xs: &[f32], i: usize) -> (f32, f32) {
    let last = xs.len().saturating_sub(1);
    match i {
        0 => (0.0, 0.0),
        i if i == last => (1.0, 1.0),
        i => (xs[i - 1] + GAP, (xs[i + 1] - GAP).max(xs[i - 1] + GAP)),
    }
}

/// `points` moved so point `i` sits at (`x`, `y`), held to its x range and to 0..1 in y.
pub fn moved(points: &[(f32, f32)], i: usize, x: f32, y: f32) -> Vec<(f32, f32)> {
    let xs: Vec<f32> = points.iter().map(|p| p.0).collect();
    let (lo, hi) = x_range(&xs, i);
    let mut next = points.to_vec();
    if let Some(p) = next.get_mut(i) {
        *p = (x.clamp(lo, hi), y.clamp(0.0, 1.0));
    }
    next
}

/// Why `points` is no curve: fewer than two, not finite, out of 0..1, x not rising, or ends off 0 and 1.
pub fn invalid(points: &[(f32, f32)]) -> Option<&'static str> {
    if points.len() < 2 {
        return Some("fewer than two points");
    }
    if points
        .iter()
        .any(|&(x, y)| !(0.0..=1.0).contains(&x) || !(0.0..=1.0).contains(&y))
    {
        return Some("a point outside 0..1");
    }
    if points.windows(2).any(|w| w[1].0 <= w[0].0) {
        return Some("x not rising");
    }
    if points[0].0 != 0.0 || points[points.len() - 1].0 != 1.0 {
        return Some("ends not at x 0 and 1");
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ends_stay_and_inner_points_keep_their_order() {
        let p = [(0.0, 0.0), (0.5, 0.5), (1.0, 1.0)];
        assert_eq!(
            moved(&p, 0, 0.3, 0.2),
            vec![(0.0, 0.2), (0.5, 0.5), (1.0, 1.0)]
        );
        assert_eq!(moved(&p, 1, 2.0, -1.0)[1], (0.99, 0.0));
        assert_eq!(moved(&p, 1, -1.0, 0.7)[1], (0.01, 0.7));
        assert_eq!(moved(&p, 2, 0.4, 0.9)[2], (1.0, 0.9));
    }

    #[test]
    fn invalid_curves_say_why() {
        assert_eq!(invalid(&[(0.0, 0.0)]), Some("fewer than two points"));
        assert_eq!(
            invalid(&[(0.0, 0.0), (0.0, 1.0), (1.0, 1.0)]),
            Some("x not rising")
        );
        assert_eq!(
            invalid(&[(0.1, 0.0), (1.0, 1.0)]),
            Some("ends not at x 0 and 1")
        );
        assert_eq!(
            invalid(&[(0.0, f32::NAN), (1.0, 1.0)]),
            Some("a point outside 0..1")
        );
        assert_eq!(invalid(&[(0.0, 0.0), (1.0, 1.0)]), None);
    }
}
