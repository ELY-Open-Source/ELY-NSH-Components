//! GaugeChart: a 270° dial, a 1pt track with eleven ticks, the accent arc to the value eased in 200 ms, the value in mono at its center and the ends in mono under the arc.

use std::f32::consts::PI;

use nsh_base::theme;
use nsh_core::{AccessibilityValue, canvas::LineCap, prelude::*};

use super::{
    chart::notice,
    resolve,
    tokens::{FONT_MONO, LINE, Size, TEXT_LABEL, WEIGHT_VALUE},
    typography::label,
};
use crate::{
    copy,
    headless::{
        chart::number,
        motion::{ENTER_MS, animate, ease_out},
    },
};

/// The props of [`GaugeChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct GaugeChartProps {
    /// The name above it, uppercased; also what screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The reading, from `min` to `max`.
    #[prop(default)]
    pub value: Prop<f64>,
    /// The dial's start.
    #[prop(default)]
    pub min: Prop<f64>,
    /// The dial's end.
    #[prop(default = 100.0)]
    pub max: Prop<f64>,
    /// Small, default or large dial.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// Where the dial starts: 135° clockwise from three o'clock, so its 270° open at the bottom.
const START: f32 = 0.75 * PI;
/// How far the dial sweeps.
const SWEEP: f32 = 1.5 * PI;

/// The dial's diameter and arc width per size step.
fn dial(size: Size) -> (f32, f32) {
    match size {
        Size::Small => (96.0, 4.0),
        Size::Default => (144.0, 6.0),
        Size::Large => (192.0, 8.0),
    }
}

/// The value as a share of the dial; an error when the dial is empty, a number a chart cannot draw, or the value lies outside it.
pub fn share(value: f64, min: f64, max: f64) -> Result<f32, String> {
    if let Some(why) = crate::headless::chart::invalid(&[value, min, max]) {
        return Err(why);
    }
    if max <= min || !(min..=max).contains(&value) {
        return Err(copy::GAUGE_OUT_OF_RANGE
            .replace("{value}", &number(value))
            .replace("{min}", &number(min))
            .replace("{max}", &number(max)));
    }
    Ok(((value - min) / (max - min)) as f32)
}

/// A dial over NSH's canvas: the value arc and its center number move together; a value outside the dial shows why instead.
#[component]
pub fn GaugeChart(props: GaugeChartProps) -> impl IntoElement {
    let checked = computed(move || {
        let out = share(props.value.get(), props.min.get(), props.max.get());
        if let Err(e) = &out {
            log::error!("GaugeChart: {e}");
        }
        out
    });
    let shown = animated_value(checked.get_untracked().unwrap_or(0.0));
    effect(move || {
        if let Ok(to) = checked.get() {
            animate(shown, to, ENTER_MS, ease_out());
        }
    });
    let drawing = move || {
        let (d, width) = dial(props.size.get());
        let t = theme();
        let (c, r) = (d / 2.0, d / 2.0 - width);
        let mut p = Painter::new()
            .line_cap(LineCap::Butt)
            .line_width(LINE.0)
            .stroke_color(resolve(t.border))
            .begin_path()
            .arc(c, c, r, START, START + SWEEP)
            .stroke()
            .stroke_color(resolve(t.muted_foreground));
        for i in 0..=10 {
            let a = START + SWEEP * i as f32 / 10.0;
            let (inner, outer) = (r - width - 4.0, r - width);
            p = p
                .begin_path()
                .move_to(c + inner * a.cos(), c + inner * a.sin())
                .line_to(c + outer * a.cos(), c + outer * a.sin())
                .stroke();
        }
        p.line_width(width)
            .stroke_color(resolve(t.primary))
            .begin_path()
            .arc(c, c, r, START, &shown.mul(SWEEP).add(START))
            .stroke()
    };
    let spoken = move || -> SharedString {
        copy::GAUGE_VALUE
            .replace("{value}", &number(props.value.get()))
            .replace("{max}", &number(props.max.get()))
            .into()
    };
    let end = |v: SharedString| {
        text(v)
            .font_family(FONT_MONO.family)
            .text_size(TEXT_LABEL)
            .font_weight(WEIGHT_VALUE)
            .text_color(move || theme().muted_foreground)
    };
    // The dial is built once per state (drawn or not); the value moves in place.
    let drawn = computed(move || checked.with(Result::is_ok));
    let body = move || -> AnyElement {
        if !drawn.get() {
            return notice(move || SharedString::from(checked.get().err().unwrap_or_default()))
                .into_element();
        }
        let d = move || px(dial(props.size.get()).0);
        view()
            .flex_col()
            .items_center()
            .role(AccessibilityRole::Progressbar)
            .label(move || props.label.get())
            .accessibility_value(move || {
                Some(AccessibilityValue {
                    min: Some(props.min.get() as f32),
                    max: Some(props.max.get() as f32),
                    now: Some(props.value.get() as f32),
                    text: Some(spoken().as_str().into()),
                })
            })
            .child(
                view()
                    .relative()
                    .w(d)
                    .h(d)
                    .items_center()
                    .justify_center()
                    .child(canvas(drawing).absolute().inset_0())
                    .child(
                        text(move || SharedString::from(number(props.value.get())))
                            .font_family(FONT_MONO.family)
                            .tabular_nums()
                            .text_size(move || {
                                px(match props.size.get() {
                                    Size::Small => 16.0,
                                    Size::Default => 24.0,
                                    Size::Large => 32.0,
                                })
                            })
                            .text_color(move || theme().foreground),
                    ),
            )
            .child(
                view()
                    .flex_row()
                    .justify_between()
                    .w(move || px(dial(props.size.get()).0 * 0.7))
                    .mt(px(-16.0))
                    .accessibility_elements_hidden(true)
                    .child(end(number(props.min.get()).into()))
                    .child(end(number(props.max.get()).into())),
            )
            .into_element()
    };
    view()
        .flex_col()
        .gap(px(8.0))
        .items_start()
        .child(label(props.label).accessibility_elements_hidden(true))
        .child(dynamic(body))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_share_holds_the_value_inside_its_dial() {
        assert_eq!(share(25.0, 0.0, 100.0), Ok(0.25));
        assert_eq!(share(-6.0, -12.0, 0.0), Ok(0.5));
        assert_eq!(
            share(120.0, 0.0, 100.0).unwrap_err(),
            "Value 120 is outside 0 to 100"
        );
        assert!(share(1.0, 5.0, 5.0).is_err());
        assert!(share(f64::NAN, 0.0, 1.0).is_err());
    }

    #[test]
    fn dials_sit_on_the_grid() {
        for s in [Size::Small, Size::Default, Size::Large] {
            let (d, w) = dial(s);
            assert_eq!(d % 4.0, 0.0);
            assert_eq!(w % 2.0, 0.0);
        }
    }
}
