//! Summaries the distribution charts draw: a box plot's five numbers with its outliers, a histogram's bins.

/// A group's box: whiskers at the most extreme values within 1.5 interquartile ranges of the box, the rest outliers.
#[derive(Debug, Clone, PartialEq)]
pub struct Quartiles {
    pub min: f64,
    pub q1: f64,
    pub median: f64,
    pub q3: f64,
    pub max: f64,
    pub outliers: Vec<f64>,
}

/// The `p` quantile of sorted `v`, interpolated between neighbours (Hyndman and Fan type 7), weighted so no difference overflows.
fn quantile(v: &[f64], p: f64) -> f64 {
    let h = (v.len() - 1) as f64 * p;
    let (lo, hi) = (h.floor() as usize, h.ceil() as usize);
    let f = h - lo as f64;
    v[lo] * (1.0 - f) + v[hi] * f
}

/// The box of `values`; none for no values or any a chart cannot draw.
pub fn quartiles(values: &[f64]) -> Option<Quartiles> {
    if values.is_empty() || super::chart::invalid(values).is_some() {
        return None;
    }
    let mut v = values.to_vec();
    v.sort_by(f64::total_cmp);
    let (q1, median, q3) = (quantile(&v, 0.25), quantile(&v, 0.5), quantile(&v, 0.75));
    // Half ranges, so values near the ends of f64 do not overflow; the median always lies inside.
    let reach = 1.5 * (q3 / 2.0 - q1 / 2.0);
    let (lo, hi) = (q1 - 2.0 * reach, q3 + 2.0 * reach);
    let inside = |x: &f64| (lo..=hi).contains(x);
    Some(Quartiles {
        min: v.iter().copied().find(inside).unwrap_or(median),
        q1,
        median,
        q3,
        max: v.iter().copied().rfind(inside).unwrap_or(median),
        outliers: v.into_iter().filter(|x| !inside(x)).collect(),
    })
}

/// One histogram bin: from `from` up to `to`, the last one closed, and how many values fall in it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bin {
    pub from: f64,
    pub to: f64,
    pub count: u32,
}

/// `values` in `count` equal bins over their extent; 0 takes Sturges' rule. Empty for no values; an error says why values cannot be drawn.
pub fn bins(values: &[f64], count: u32) -> Result<Vec<Bin>, String> {
    if let Some(why) = super::chart::invalid(values) {
        return Err(why);
    }
    if values.is_empty() {
        return Ok(Vec::new());
    }
    let n = if count == 0 {
        (values.len() as f64).log2().ceil() as u32 + 1
    } else {
        count
    };
    let [lo, hi] = super::chart::extent(values);
    let width = (hi - lo) / n as f64;
    let mut out: Vec<Bin> = (0..n)
        .map(|i| Bin {
            from: lo + width * i as f64,
            to: if i + 1 == n {
                hi
            } else {
                lo + width * (i + 1) as f64
            },
            count: 0,
        })
        .collect();
    for v in values {
        let i = (((v - lo) / width) as usize).min(n as usize - 1);
        out[i].count += 1;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_box_interpolates_its_quartiles_and_sets_far_values_apart() {
        let q = quartiles(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 100.0]).unwrap();
        assert_eq!((q.q1, q.median, q.q3), (3.0, 5.0, 7.0));
        assert_eq!((q.min, q.max), (1.0, 8.0));
        assert_eq!(q.outliers, vec![100.0]);
        assert_eq!(quartiles(&[]), None);
        assert_eq!(quartiles(&[1.0, f64::NAN]), None);
        let one = quartiles(&[4.0]).unwrap();
        assert_eq!((one.min, one.median, one.max), (4.0, 4.0, 4.0));
    }

    #[test]
    fn the_magnitude_bound_stays_finite_and_past_it_is_refused() {
        let m = super::super::chart::MAGNITUDE;
        let q = quartiles(&[-m, m]).unwrap();
        assert!(
            [q.min, q.q1, q.median, q.q3, q.max]
                .iter()
                .all(|v| v.is_finite())
        );
        assert_eq!((q.min, q.max), (-m, m));
        let b = bins(&[-m, m], 2).unwrap();
        assert!(b.iter().all(|b| b.from.is_finite() && b.to.is_finite()));
        assert_eq!(b.iter().map(|b| b.count).collect::<Vec<_>>(), vec![1, 1]);
        assert_eq!(quartiles(&[-1e308, 1e308]), None);
        assert!(bins(&[-1e308, 1e308], 2).is_err());
    }

    #[test]
    fn bins_cover_the_extent_and_count_every_value_once() {
        let b = bins(&[0.0, 1.0, 2.0, 3.0, 4.0, 10.0], 5).unwrap();
        assert_eq!(b.len(), 5);
        assert_eq!((b[0].from, b[4].to), (0.0, 10.0));
        assert_eq!(b.iter().map(|b| b.count).sum::<u32>(), 6);
        assert_eq!(b[4].count, 1);
        assert_eq!(bins(&[1.0; 8], 0).unwrap().len(), 4);
        assert!(bins(&[1.0, f64::INFINITY], 3).is_err());
        assert!(bins(&[], 3).unwrap().is_empty());
    }
}
