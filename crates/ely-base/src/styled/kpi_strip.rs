//! 0157 KpiStrip: a row of labelled readings split by rules, each flashing when it changes (reference image 4 readout strip, image 6 status bar).

use nsh_core::prelude::*;

use crate::{
    styled::text::typeset,
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`KpiStrip`]; `strip` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum KpiStripVariant {
    /// One framed row; cells wrap two across when narrow.
    #[default]
    Strip,
    /// An ink bar with bone readings.
    Ink,
}

/// The props of [`KpiStrip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KpiStripProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The reading names.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The readings with their units, one per name.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<KpiStripVariant>,
}

/// The narrowest a cell gets before the strip wraps.
const CELL: f32 = space::S9.0 * 1.75;

/// A telemetry strip: a reading that changes lights its cell vermilion for a moment.
#[component]
pub fn KpiStrip(props: KpiStripProps) -> impl IntoElement {
    let ink = move || props.variant.get() == KpiStripVariant::Ink;
    let wide = signal(0.0_f32);
    let across = move || {
        let n = props.items.with(Vec::len).max(1);
        if wide.get() >= CELL * n as f32 { n } else { 2.min(n) }
    };
    let cell = move |name: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        let reading = move || props.values.with(|v| v.get(index.get()).cloned().unwrap_or_default());
        let flash = animated_value(0.0);
        let first = signal(true);
        effect(move || {
            reading();
            if first.get_untracked() {
                first.set(false);
            } else if !reduce_motion() {
                flash.keyframes([Keyframe::new(1.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::EMPHASIS).easing(motion::OUT));
            }
        });
        view()
            .accessible(true)
            .label(move || format!("{} {}", name.get(), reading()))
            .relative()
            .w(move || Length::from(px(wide.get() / across() as f32)))
            .gap(space::S1)
            .p(space::S3)
            .border_r(stroke::HAIRLINE)
            .border_b(stroke::HAIRLINE)
            .border_color(move || if ink() { color::muted_foreground() } else { color::border() })
            .child(view().absolute().inset(space::S0).bg(color::accent).bind_opacity(&flash))
            .child(typeset(text(name), text::MICRO).uppercase().number_of_lines(1).text_color(move || if ink() { color::background() } else { color::muted_foreground() }))
            .child(typeset(text(reading), text::TITLE).number_of_lines(1).text_color(move || if ink() { color::background() } else { color::foreground() }))
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::List)
        .label(props.label)
        .w_full()
        .flex_row()
        .flex_wrap()
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(move || if ink() { color::foreground() } else { color::card() })
        .overflow_hidden()
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0 - stroke::BORDER.0 * 2.0))
        .child(each(props.items, SharedString::clone, cell))
}
