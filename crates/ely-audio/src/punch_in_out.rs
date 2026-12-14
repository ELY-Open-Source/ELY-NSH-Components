//! 1335 PunchInOut: recording over part of a take: off, punch in, or punch in and out, the bars it records with two thumbs, a lamp while armed, and the range as words. (compose 39f40aa2)

use ely_nsh_base::{LedIndicatorVariant, NumberRange, Size, SliderVariant, StackVariant, TextVariant, led_indicator, segmented_control, slider, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PunchInOut`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PunchInOutProps {
    /// The first bar, from 1.
    #[prop(default)]
    pub start: Prop<f64>,
    /// The last bar.
    #[prop(default)]
    pub end: Prop<f64>,
    /// Bars in the song.
    #[prop(default)]
    pub total: Prop<f64>,
    /// Bar or range slider.
    #[prop(default)]
    pub variant: Prop<PunchInOutVariant>,
}

/// The looks of [`PunchInOut`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PunchInOutVariant {
    /// A range slider.
    #[default]
    Range,
    /// A bar slider.
    Bar,
}

/// What a [`PunchInOut`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PunchInOutEvent {
    /// The mode changed: 0 off, 1 in, 2 in and out.
    #[args(mode)]
    Mode(u32),
    /// The range moved.
    #[args(start, end)]
    Change(f64, f64),
}

/// recording over part of a take: off, punch in, or punch in and out, the bars it records with two thumbs, a lamp while armed, and the range as words.
#[component]
pub fn PunchInOut(props: PunchInOutProps, cx: Scope<PunchInOutEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let mode = signal(0u32);
            let span = signal((props.start.get_untracked(), props.end.get_untracked()));
            let words = move || { let (a, b) = span.get(); SharedString::from(copy::PI_RANGE().replace("{start}", &format!("{a:.0}")).replace("{end}", &format!("{b:.0}"))) };
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segmented_control().label(copy::PI_MODE()).items(split(copy::PI_MODES())).value(Prop::bind(move || mode.get())).size(Size::Small).on_change(move |i: &u32| { mode.set(*i); cx.emit(PunchInOutEvent::Mode(*i)) })
                        )
                        .child(
                            led_indicator().label(copy::PI_ARMED()).lit(Prop::bind(move || mode.get() > 0)).on(copy::PI_ARMED_ON()).off(copy::PI_ARMED_OFF()).variant(LedIndicatorVariant::Accent).size(Size::Small)
                        )
                )
                .child(
                    slider().label(copy::PI_BARS()).format(copy::PI_BAR()).thumbs(split(copy::PI_THUMBS())).value(Prop::bind(move || { let (a, b) = span.get(); vec![a, b] })).range(Prop::bind(move || NumberRange::new(1.0, props.total.get().max(2.0), 1.0))).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { PunchInOutVariant::Range => SliderVariant::Range, PunchInOutVariant::Bar => SliderVariant::Bar }))
                        .on_change(move |v: &Vec<f64>| { let a = v.first().copied().unwrap_or(1.0); let b = v.get(1).copied().unwrap_or(a); span.set((a, b)); cx.emit(PunchInOutEvent::Change(a, b)) })
                )
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(words))
                )
        })
    })
}
