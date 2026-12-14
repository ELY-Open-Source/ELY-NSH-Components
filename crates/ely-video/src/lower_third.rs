//! 1418 LowerThird: a lower third: the name and role as they show on screen, how it comes in, and how long it stays. (compose dd463052)

use ely_nsh_base::{FrameVariant, HeadingVariant, NumberRange, Size, SliderVariant, StackVariant, TextVariant, frame, heading, segmented_control, slider, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LowerThird`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LowerThirdProps {
    /// The person's name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Their role or place.
    #[prop(default)]
    pub role: Prop<SharedString>,
    /// How long it stays on screen.
    #[prop(default)]
    pub seconds: Prop<f64>,
    /// Bracket or ruler frame.
    #[prop(default)]
    pub variant: Prop<LowerThirdVariant>,
}

/// The looks of [`LowerThird`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LowerThirdVariant {
    /// A bracket frame.
    #[default]
    Bracket,
    /// A ruler frame.
    Ruler,
}

/// What a [`LowerThird`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LowerThirdEvent {
    /// The way in changed: 0 slide, 1 wipe, 2 fade.
    #[args(entry)]
    Entry(u32),
    /// The time on screen moved.
    #[args(seconds)]
    Seconds(f64),
}

/// a lower third: the name and role as they show on screen, how it comes in, and how long it stays.
#[component]
pub fn LowerThird(props: LowerThirdProps, cx: Scope<LowerThirdEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    frame().tag(copy::LT_PREVIEW()).variant(Prop::bind(move || match props.variant.get() { LowerThirdVariant::Bracket => FrameVariant::Bracket, LowerThirdVariant::Ruler => FrameVariant::Ruler }))
                        .child(
                            heading().text(props.name).variant(HeadingVariant::Section)
                        )
                        .child(
                            text().variant(TextVariant::Muted).text(props.role)
                        )
                )
                .child(
                    segmented_control().label(copy::LT_ENTRY()).items(split(copy::LT_ENTRIES())).size(Size::Small).on_change(move |i: &u32| cx.emit(LowerThirdEvent::Entry(*i)))
                )
                .child(
                    slider().label(copy::LT_HOLD()).format(copy::LT_SECONDS()).value(Prop::bind(move || vec![props.seconds.get()])).range(NumberRange::new(1.0, 15.0, 0.5)).variant(SliderVariant::Steps).size(Size::Small)
                        .on_change(move |v: &Vec<f64>| cx.emit(LowerThirdEvent::Seconds(v.first().copied().unwrap_or(0.0))))
                )
        })
    })
}
