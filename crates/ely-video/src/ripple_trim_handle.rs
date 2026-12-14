//! 1393 RippleTrimHandle: the trim between two clips: the trim mode, the clip out and clip in either side of a frame count to drag, and a lamp for a ripple. (compose dd463052)

use ely_nsh_base::{LedIndicatorVariant, NumberRange, SegmentedControlVariant, Size, StackVariant, TextVariant, led_indicator, scrubbable_number, segmented_control, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RippleTrimHandle`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RippleTrimHandleProps {
    /// The clip before the cut.
    #[prop(default)]
    pub outgoing: Prop<SharedString>,
    /// The clip after the cut.
    #[prop(default)]
    pub incoming: Prop<SharedString>,
    /// The trim in frames, minus to the left.
    #[prop(default)]
    pub frames: Prop<f64>,
    /// Outline or solid modes.
    #[prop(default)]
    pub variant: Prop<RippleTrimHandleVariant>,
}

/// The looks of [`RippleTrimHandle`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RippleTrimHandleVariant {
    /// Outline mode keys.
    #[default]
    Outline,
    /// Solid mode keys.
    Solid,
}

/// What a [`RippleTrimHandle`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RippleTrimHandleEvent {
    /// The trim mode changed: 0 ripple, 1 roll, 2 slip, 3 slide.
    #[args(mode)]
    Mode(u32),
    /// The trim moved.
    #[args(frames)]
    Trim(f64),
}

/// the trim between two clips: the trim mode, the clip out and clip in either side of a frame count to drag, and a lamp for a ripple.
#[component]
pub fn RippleTrimHandle(props: RippleTrimHandleProps, cx: Scope<RippleTrimHandleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let mode = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::RT_MODE()).items(split(copy::RT_MODES())).value(Prop::bind(move || mode.get())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { RippleTrimHandleVariant::Outline => SegmentedControlVariant::Outline, RippleTrimHandleVariant::Solid => SegmentedControlVariant::Solid }))
                        .on_change(move |i: &u32| { mode.set(*i); cx.emit(RippleTrimHandleEvent::Mode(*i)) })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            text().variant(TextVariant::Muted).text(props.outgoing)
                        )
                        .child(
                            scrubbable_number().label(copy::RT_TRIM()).format(copy::RT_FRAMES()).value(props.frames).range(NumberRange::new(-240.0, 240.0, 1.0)).size(Size::Small).on_change(move |v: &f64| cx.emit(RippleTrimHandleEvent::Trim(*v)))
                        )
                        .child(
                            text().variant(TextVariant::Muted).text(props.incoming)
                        )
                )
                .child(
                    led_indicator().label(copy::RT_RIPPLE()).lit(Prop::bind(move || mode.get() == 0)).on(copy::RT_SHIFTS()).off(copy::RT_HOLDS()).variant(LedIndicatorVariant::Accent).size(Size::Small)
                )
        })
    })
}
