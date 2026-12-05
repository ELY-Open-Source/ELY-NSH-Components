//! ProgressBar and ProgressRing: how far work is, the fill eased to each new value on the UI thread.

use std::f32::consts::{FRAC_PI_2, TAU};

use nsh_base::theme;
use nsh_core::{AccessibilityValue, TransformKind, canvas::LineCap, prelude::*};

use super::{
    resolve,
    spinner::{TICKS, spoken, ticks},
    tokens::{FONT_MONO, LINE, RADIUS, SPACE_SMALL, Size},
    typography::label,
};
use crate::headless::{
    motion::{ENTER_MS, QUICK_MS, animate, ease_out},
    press::{cycle, cycle_cell},
};

/// The look of a [`ProgressBar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProgressBarVariant {
    /// A 2pt rail filled with the accent.
    #[default]
    Default,
    /// A row of LED cells lit up to the value.
    Segmented,
}

/// The props of [`ProgressBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ProgressBarProps {
    /// What is in progress, uppercased above the bar; also what screen readers say.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// How far, 0 to 100; none while the length is unknown.
    #[prop(default)]
    pub value: Prop<Option<f64>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ProgressBarVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The props of [`ProgressRing`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ProgressRingProps {
    /// What is in progress, for screen readers.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// How far, 0 to 100; none while the length is unknown, which turns it into a spinner.
    #[prop(default)]
    pub value: Prop<Option<f64>>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// LED cells in a segmented bar.
const CELLS: usize = 24;
/// One sweep of the unknown-length pulse across the cells: 40 ms per cell.
const SWEEP_MS: f32 = 960.0;

/// A value as a fraction of 0 to 100, held to that range; a value that is not a number counts as unknown.
fn fraction(value: Option<f64>) -> Option<f32> {
    value
        .filter(|v| v.is_finite())
        .map(|v| (v as f32 / 100.0).clamp(0.0, 1.0))
}

/// The value as the readout shows it: a whole percent, nothing while unknown.
fn percent(value: Option<f64>) -> SharedString {
    fraction(value).map_or_else(SharedString::default, |f| {
        SharedString::from(format!("{}%", (f * 100.0).round() as u32))
    })
}

/// The fraction, eased to each new value in 200 ms; it holds still while the value is unknown.
fn tween(value: Prop<Option<f64>>) -> AnimatedValue {
    let shown = animated_value(fraction(value.get_untracked()).unwrap_or(0.0));
    effect(move || {
        if let Some(v) = value.get().filter(|v| !v.is_finite()) {
            log::error!(target: "ely_nsh::progress", "value {v} is not a number; shown as unknown");
        }
        if let Some(to) = fraction(value.get()) {
            animate(shown, to, ENTER_MS, ease_out());
        }
    });
    shown
}

/// What screen readers hear: a progress bar from 0 to 100, with no value while unknown.
fn reading(value: Option<f64>) -> Option<AccessibilityValue> {
    fraction(value).map(|f| AccessibilityValue {
        min: Some(0.0),
        max: Some(100.0),
        now: Some(f * 100.0),
        text: None,
    })
}

fn rail(size: Size) -> f32 {
    match size {
        Size::Small => 4.0,
        Size::Default => 8.0,
        Size::Large => 12.0,
    }
}

/// A rail or a row of cells under the name and the percent; unknown length pulses the fill, or sweeps the cells.
#[component]
pub fn ProgressBar(props: ProgressBarProps) -> impl IntoElement {
    let shown = tween(props.value);
    let known = move || fraction(props.value.get()).is_some();
    let h = move || px(rail(props.size.get()));
    let fill = move || {
        let pulse = cycle(2, 480.0);
        let layer = || view().absolute().inset_0().bg(move || theme().primary);
        [
            layer()
                .origin_left()
                .bind_transform(TransformKind::ScaleX, &shown)
                .style_when(move || !known(), |s| s.hidden()),
            layer()
                .bind_opacity(&cycle_cell(&pulse, 0, 2, 0.0))
                .style_when(known, |s| s.hidden()),
        ]
    };
    let cells = move || {
        let sweep = cycle(CELLS, SWEEP_MS);
        let lit = || view().absolute().inset_0().bg(move || theme().primary);
        view().flex_row().gap(px(2.0)).w_full().children(
            (0..CELLS)
                .map(|i| {
                    let at = (i as f32 + 0.5) / CELLS as f32;
                    let input: Vec<f32> = (0..=CELLS).map(|c| c as f32).collect();
                    let swept: Vec<f32> = (0..=CELLS)
                        .map(|c| if c % CELLS == i { 1.0 } else { 0.0 })
                        .collect();
                    view()
                        .flex_1()
                        .h(h)
                        .relative()
                        .border(LINE)
                        .border_color(move || theme().border)
                        .bg(move || theme().background)
                        .child(
                            lit()
                                .opacity(move || {
                                    let on = fraction(props.value.get()).is_some_and(|f| f >= at);
                                    if on { 1.0_f32 } else { 0.0 }
                                })
                                .transition_opacity()
                                .duration(QUICK_MS)
                                .style_when(move || !known(), |s| s.hidden()),
                        )
                        .child(
                            lit()
                                .bind_opacity(&sweep.interpolate(&input, &swept))
                                .style_when(known, |s| s.hidden()),
                        )
                })
                .collect::<Vec<_>>(),
        )
    };
    let bar = match props.variant.get_untracked() {
        ProgressBarVariant::Default => view()
            .relative()
            .w_full()
            .h(h)
            .rounded(RADIUS)
            .border(LINE)
            .border_color(move || theme().border)
            .bg(move || theme().background)
            .overflow_hidden()
            .children(fill())
            .into_element(),
        ProgressBarVariant::Segmented => cells().into_element(),
    };
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .w_full()
        .role(AccessibilityRole::Progressbar)
        .label(move || spoken(props.label.get()))
        .accessibility_value(move || reading(props.value.get()))
        .child(
            view()
                .flex_row()
                .justify_between()
                .items_center()
                .child(label(props.label))
                .child(
                    text(move || percent(props.value.get()))
                        .font_family(FONT_MONO.family)
                        .tabular_nums()
                        .text_size(px(12.0))
                        .text_color(move || theme().foreground),
                ),
        )
        .child(bar)
}

fn ring(size: Size) -> (f32, f32) {
    match size {
        Size::Small => (32.0, 2.0),
        Size::Default => (48.0, 3.0),
        Size::Large => (64.0, 4.0),
    }
}

/// A hairline circle with the accent arc from twelve o'clock and the percent inside; unknown length shows the spinner's ticks.
#[component]
pub fn ProgressRing(props: ProgressRingProps) -> impl IntoElement {
    let shown = tween(props.value);
    let turn = cycle(TICKS, 960.0);
    let d = move || ring(props.size.get()).0;
    let drawing = move || {
        let (d, width) = ring(props.size.get());
        let t = theme();
        if fraction(props.value.get()).is_none() {
            return ticks(Painter::new(), &turn, 0.0, 0.0, d);
        }
        let (c, r) = (d / 2.0, d / 2.0 - width / 2.0);
        Painter::new()
            .line_cap(LineCap::Butt)
            .line_width(LINE.0)
            .stroke_color(resolve(t.border))
            .begin_path()
            .arc(c, c, r, 0.0, TAU)
            .stroke()
            .line_width(width)
            .stroke_color(resolve(t.primary))
            .begin_path()
            .arc(c, c, r, -FRAC_PI_2, &shown.mul(TAU).sub(FRAC_PI_2))
            .stroke()
    };
    view()
        .relative()
        .w(move || px(d()))
        .h(move || px(d()))
        .items_center()
        .justify_center()
        .role(AccessibilityRole::Progressbar)
        .label(move || spoken(props.label.get()))
        .accessibility_value(move || reading(props.value.get()))
        .child(canvas(drawing).absolute().inset_0())
        .child(
            text(move || percent(props.value.get()))
                .font_family(FONT_MONO.family)
                .tabular_nums()
                .text_size(move || {
                    px(if props.size.get() == Size::Small {
                        10.0
                    } else {
                        12.0
                    })
                })
                .text_color(move || theme().foreground),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_hold_to_0_to_100_and_unknown_reads_as_nothing() {
        assert_eq!(fraction(Some(42.0)), Some(0.42));
        assert_eq!(fraction(Some(140.0)), Some(1.0));
        assert_eq!(fraction(Some(-3.0)), Some(0.0));
        assert_eq!(fraction(None), None);
        assert_eq!(percent(Some(41.6)), "42%");
        assert_eq!(percent(None), "");
        assert!(reading(None).is_none());
    }

    #[test]
    fn sizes_sit_on_the_grid() {
        for s in [Size::Small, Size::Default, Size::Large] {
            assert_eq!(ring(s).0 % 4.0, 0.0);
        }
    }
}
