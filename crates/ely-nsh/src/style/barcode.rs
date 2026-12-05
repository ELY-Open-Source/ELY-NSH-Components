//! Barcode: a value as Code 128 bars under its label; QrCode is its matrix look.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    resolve,
    tokens::{SPACE_SMALL, Size},
    typography::{label, value},
};
use crate::{alias, headless::codes};

/// The look of a [`Barcode`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BarcodeVariant {
    /// Code 128 bars, set B: printable ASCII.
    #[default]
    Linear,
    /// A QR matrix (QrCode): any text, links most of all.
    Matrix,
}

/// The props of [`Barcode`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BarcodeProps {
    /// The uppercase name above it; also what screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// What it encodes.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<BarcodeVariant>,
    /// Small, default or large modules.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// Points per module.
fn module(size: Size) -> f32 {
    match size {
        Size::Small => 2.0,
        Size::Default => 3.0,
        Size::Large => 4.0,
    }
}

/// Modules of quiet ground around a code, as each standard asks.
fn quiet(variant: BarcodeVariant) -> usize {
    match variant {
        BarcodeVariant::Linear => 10,
        BarcodeVariant::Matrix => 4,
    }
}

/// Bars stand this many modules tall.
const BAR_MODULES: f32 = 20.0;

/// The code as `(columns, rows of modules)`; an error names the value.
fn modules(variant: BarcodeVariant, value: &str) -> Result<(usize, Vec<Vec<bool>>), String> {
    match variant {
        BarcodeVariant::Linear => codes::code128(value).map(|bars| (bars.len(), vec![bars])),
        BarcodeVariant::Matrix => {
            codes::qr(value).map(|(w, m)| (w, m.chunks(w).map(<[bool]>::to_vec).collect()))
        }
    }
}

/// Dark modules on a light quiet margin in either scheme, at its own width or narrower in whole-point modules; a value it cannot encode, or a code that cannot keep 1pt modules in the room it has, shows the value in mono and logs an error.
#[component]
pub fn Barcode(props: BarcodeProps) -> impl IntoElement {
    let code = computed(move || {
        let (variant, value) = (props.variant.get(), props.value.get());
        modules(variant, &value)
            .inspect_err(
                |e| log::error!(target: "ely_nsh::barcode", "{e}; the value shows as text"),
            )
            .ok()
    });
    let room = signal(None::<f32>);
    let span = move || {
        let q = quiet(props.variant.get()) as f32;
        code.with(|c| c.as_ref().map(|(w, _)| *w as f32 + 2.0 * q))
    };
    let own = move || module(props.size.get());
    let m = move || span().and_then(|n| fit(own(), room.get().unwrap_or(n * own()), n));
    effect(move || {
        if let (Some(n), Some(r), None) = (span(), room.get(), m()) {
            log::error!(
                target: "ely_nsh::barcode",
                "{n} modules need {n} pt and the room is {r} pt; the value shows as text"
            );
        }
    });
    let extent = move || match (props.variant.get(), span(), m()) {
        (BarcodeVariant::Linear, Some(n), Some(m)) => (n * m, BAR_MODULES * m),
        (BarcodeVariant::Matrix, Some(n), Some(m)) => (n * m, n * m),
        _ => (0.0, 0.0),
    };
    let drawing = canvas(move || {
        let variant = props.variant.get();
        let m = m().unwrap_or(0.0);
        let q = quiet(variant) as f32 * m;
        let (w, h) = extent();
        let (dark, light) = polarity(resolve(theme().foreground), resolve(theme().background));
        let mut p = Painter::new()
            .fill_color(light)
            .fill_rect(px(0.0), px(0.0), px(w), px(h))
            .fill_color(dark);
        code.with(|c| {
            if let Some((_, rows)) = c {
                let tall = variant == BarcodeVariant::Linear;
                for (y, row) in rows.iter().enumerate() {
                    for (x, n) in codes::runs(row.iter().copied()) {
                        let top = if tall { 0.0 } else { q + y as f32 * m };
                        let height = if tall { h } else { m };
                        p = std::mem::take(&mut p).fill_rect(
                            px(q + x as f32 * m),
                            px(top),
                            px(n as f32 * m),
                            px(height),
                        );
                    }
                }
            }
        });
        p
    })
    .w(move || px(extent().0))
    .h(move || px(extent().1));
    let drawn = move || m().is_some();
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .role(move || {
            if m().is_some() {
                AccessibilityRole::Image
            } else {
                AccessibilityRole::Group
            }
        })
        .label(move || props.label.get())
        .child(label(props.label))
        .child(
            view()
                .w(move || px(span().map_or(0.0, |n| n * own())))
                .max_w(percentage(1.0))
                .on_layout(move |b: &Bounds<Points>| room.set(Some(b.size.width.0)))
                .child(drawing),
        )
        .child(when(move || !drawn(), move || value(props.value)))
}

/// Points per module: the largest whole point up to the size's own that fits `modules` in `room`; none when even 1pt does not.
fn fit(own: f32, room: f32, modules: f32) -> Option<f32> {
    let m = own.min((room / modules).floor());
    (m >= 1.0).then_some(m)
}

/// Dark modules and the light quiet zone, whichever of the two inks has the lower relative luminance: readers expect dark on light in both schemes.
fn polarity(foreground: Hsla, background: Hsla) -> (Hsla, Hsla) {
    if foreground.luminance() <= background.luminance() {
        (foreground, background)
    } else {
        (background, foreground)
    }
}

alias!(
    Barcode,
    BarcodeVariant::Matrix,
    #[doc = "A QR matrix of the value."]
    QrCode
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modules_shrink_to_fit_and_codes_stay_dark_on_light() {
        assert_eq!(fit(3.0, 600.0, 100.0), Some(3.0));
        assert_eq!(fit(3.0, 320.0, 150.0), Some(2.0));
        assert_eq!(fit(3.0, 320.0, 759.0), None);
        let (ink, ground) = (
            Hsla {
                h: 0.0,
                s: 0.0,
                l: 0.1,
                a: 1.0,
            },
            Hsla {
                h: 0.0,
                s: 0.0,
                l: 0.95,
                a: 1.0,
            },
        );
        assert_eq!(polarity(ink, ground), (ink, ground));
        assert_eq!(polarity(ground, ink), (ink, ground));
        let yellow = Hsla::from(Rgba {
            r: 254.0 / 255.0,
            g: 254.0 / 255.0,
            b: 0.0,
            a: 1.0,
        });
        let blue = Hsla::from(Rgba {
            r: 0.0,
            g: 0.0,
            b: 1.0,
            a: 1.0,
        });
        assert_eq!(polarity(yellow, blue), (blue, yellow));
    }

    #[test]
    fn modules_sit_on_the_grid_and_codes_keep_their_quiet_zone() {
        assert_eq!(module(Size::Large) % 4.0, 0.0);
        let (w, rows) = modules(BarcodeVariant::Matrix, "https://example.com").unwrap();
        assert_eq!(rows.len(), w);
        assert_eq!(quiet(BarcodeVariant::Matrix), 4);
        assert!(modules(BarcodeVariant::Linear, "é").is_err());
    }
}
