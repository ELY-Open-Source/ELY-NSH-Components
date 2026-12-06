//! A crop box inside a picture `w` × `h` points: moved by its top-left corner, resized by its bottom-right one, held inside the picture and to an aspect.

/// The smallest side a crop keeps, in points.
pub const MIN_SIDE: f32 = 32.0;

/// Left, top, right and bottom edges in points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crop {
    pub l: f32,
    pub t: f32,
    pub r: f32,
    pub b: f32,
}

impl Crop {
    pub fn width(&self) -> f32 {
        self.r - self.l
    }

    pub fn height(&self) -> f32 {
        self.b - self.t
    }

    /// The box as fractions of the picture: x, y, width, height.
    pub fn fractions(&self, w: f32, h: f32) -> [f32; 4] {
        if w <= 0.0 || h <= 0.0 {
            return [0.0, 0.0, 1.0, 1.0];
        }
        [self.l / w, self.t / h, self.width() / w, self.height() / h]
    }

    /// The box from fractions of the picture, held inside it.
    pub fn from_fractions(f: [f32; 4], w: f32, h: f32) -> Crop {
        let l = (f[0].clamp(0.0, 1.0) * w).min(w);
        let t = (f[1].clamp(0.0, 1.0) * h).min(h);
        Crop {
            l,
            t,
            r: (l + f[2].max(0.0) * w).min(w),
            b: (t + f[3].max(0.0) * h).min(h),
        }
    }
}

/// Where the top-left corner can go while the size stays: x from, x to, y from, y to.
pub fn move_span(c: Crop, w: f32, h: f32) -> [f32; 4] {
    [
        0.0,
        (w - c.width()).max(0.0),
        0.0,
        (h - c.height()).max(0.0),
    ]
}

/// The box with its top-left corner at (`x`, `y`), held inside the picture.
pub fn moved(c: Crop, w: f32, h: f32, x: f32, y: f32) -> Crop {
    let [x0, x1, y0, y1] = move_span(c, w, h);
    let (l, t) = (x.clamp(x0, x1), y.clamp(y0, y1));
    Crop {
        l,
        t,
        r: l + c.width(),
        b: t + c.height(),
    }
}

/// Where the bottom-right corner can go while the top-left stays: x from, x to, y from, y to; with an aspect, y follows x.
pub fn corner_span(c: Crop, w: f32, h: f32, aspect: Option<f32>) -> [f32; 4] {
    match aspect {
        Some(a) if a > 0.0 => {
            let hi = w.min(c.l + (h - c.t) * a).max(c.l);
            let lo = (c.l + MIN_SIDE.max(MIN_SIDE * a)).min(hi);
            [lo, hi, c.t + (lo - c.l) / a, c.t + (hi - c.l) / a]
        }
        _ => [
            (c.l + MIN_SIDE).min(w).max(c.l),
            w.max(c.l),
            (c.t + MIN_SIDE).min(h).max(c.t),
            h.max(c.t),
        ],
    }
}

/// The box with its bottom-right corner at (`x`, `y`), held to the picture, the smallest side and the aspect; with an aspect `y` is ignored.
pub fn resized(c: Crop, w: f32, h: f32, x: f32, y: f32, aspect: Option<f32>) -> Crop {
    let [x0, x1, y0, y1] = corner_span(c, w, h, aspect);
    let r = x.clamp(x0, x1);
    let b = match aspect {
        Some(a) if a > 0.0 => c.t + (r - c.l) / a,
        _ => y.clamp(y0, y1),
    };
    Crop { r, b, ..c }
}

/// The largest box of `aspect` centred on `c`'s centre and held inside the picture; without an aspect, `c` itself.
pub fn fit(c: Crop, w: f32, h: f32, aspect: Option<f32>) -> Crop {
    let Some(a) = aspect.filter(|a| *a > 0.0) else {
        return c;
    };
    let (cx, cy) = ((c.l + c.r) / 2.0, (c.t + c.b) / 2.0);
    let largest = w.min(h * a).max(0.0);
    let least = MIN_SIDE.max(MIN_SIDE * a).min(largest);
    let bw = (2.0 * cx.min(w - cx).min(a * cy.min(h - cy))).clamp(least, largest);
    let bh = bw / a;
    moved(
        Crop {
            l: 0.0,
            t: 0.0,
            r: bw,
            b: bh,
        },
        w,
        h,
        cx - bw / 2.0,
        cy - bh / 2.0,
    )
}

/// The whole picture, or the largest box of `aspect` centred in it.
pub fn full(w: f32, h: f32, aspect: Option<f32>) -> Crop {
    let whole = Crop {
        l: 0.0,
        t: 0.0,
        r: w,
        b: h,
    };
    match aspect.filter(|a| *a > 0.0) {
        None => whole,
        Some(a) => {
            let (bw, bh) = if w / h > a { (h * a, h) } else { (w, w / a) };
            moved(
                Crop {
                    l: 0.0,
                    t: 0.0,
                    r: bw,
                    b: bh,
                },
                w,
                h,
                (w - bw) / 2.0,
                (h - bh) / 2.0,
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const C: Crop = Crop {
        l: 100.0,
        t: 50.0,
        r: 200.0,
        b: 150.0,
    };

    #[test]
    fn a_move_keeps_the_size_inside_the_picture() {
        let m = moved(C, 300.0, 200.0, 280.0, -10.0);
        assert_eq!(
            (m.l, m.t, m.width(), m.height()),
            (200.0, 0.0, 100.0, 100.0)
        );
    }

    #[test]
    fn a_free_resize_holds_the_smallest_side_and_the_edges() {
        let r = resized(C, 300.0, 200.0, 105.0, 500.0, None);
        assert_eq!((r.r, r.b), (100.0 + MIN_SIDE, 200.0));
        assert_eq!((r.l, r.t), (C.l, C.t));
    }

    #[test]
    fn an_aspect_resize_follows_x_and_stays_inside() {
        let r = resized(C, 300.0, 200.0, 300.0, 0.0, Some(1.0));
        assert_eq!((r.r, r.b), (250.0, 200.0));
        let s = corner_span(C, 300.0, 200.0, Some(1.0));
        assert_eq!(s, [132.0, 250.0, 82.0, 200.0]);
    }

    #[test]
    fn fit_and_full_hold_the_aspect_inside() {
        let f = full(400.0, 200.0, Some(1.0));
        assert_eq!((f.l, f.t, f.r, f.b), (100.0, 0.0, 300.0, 200.0));
        let g = fit(C, 300.0, 200.0, Some(16.0 / 9.0));
        assert!((g.width() / g.height() - 16.0 / 9.0).abs() < 1e-3);
        assert!(g.l >= 0.0 && g.r <= 300.0 && g.t >= 0.0 && g.b <= 200.0);
        assert_eq!(
            full(400.0, 200.0, None).fractions(400.0, 200.0),
            [0.0, 0.0, 1.0, 1.0]
        );
    }

    #[test]
    fn a_picture_smaller_than_the_smallest_side_holds_the_crop_inside() {
        let whole = full(320.0, 20.0, None);
        let r = resized(whole, 320.0, 20.0, 320.0, 16.8, None);
        assert_eq!((r.r, r.b), (320.0, 20.0));
        let s = resized(
            full(320.0, 20.0, Some(1.0)),
            320.0,
            20.0,
            0.0,
            0.0,
            Some(1.0),
        );
        assert!(s.r <= 320.0 && s.b <= 20.0, "{s:?}");
        let [_, _, fw, fh] = r.fractions(320.0, 20.0);
        assert!(fw <= 1.0 && fh <= 1.0);
    }

    #[test]
    fn a_locked_aspect_on_a_shallow_picture_keeps_its_shape() {
        let g = fit(full(320.0, 20.0, None), 320.0, 20.0, Some(1.0));
        assert_eq!((g.width(), g.height()), (20.0, 20.0));
        assert!(g.l >= 0.0 && g.r <= 320.0);
    }

    #[test]
    fn fractions_round_trip() {
        let f = C.fractions(400.0, 200.0);
        assert_eq!(Crop::from_fractions(f, 400.0, 200.0), C);
    }
}
