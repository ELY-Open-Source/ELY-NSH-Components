//! 1752 TransitMap: a line drawn as its stations on a ticked track, the train's station filled, with tabs to switch line. (compose cd2e5442)

use ely_nsh_base::{FrameVariant, SegmentedNavVariant, StackVariant, StepIndicatorVariant, frame, segmented_nav, stack, step_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TransitMap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TransitMapProps {
    /// The lines.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// The line shown.
    #[prop(default)]
    pub line: Prop<u32>,
    /// The line's stations, in order.
    #[prop(default)]
    pub stations: Prop<Vec<SharedString>>,
    /// The station the train is at.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Stops or numbered stops.
    #[prop(default)]
    pub variant: Prop<TransitMapVariant>,
}

/// The looks of [`TransitMap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TransitMapVariant {
    /// Stops.
    #[default]
    Stops,
    /// Numbered stops.
    Numbered,
}

/// What a [`TransitMap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TransitMapEvent {
    /// Another line was picked.
    #[args(line)]
    Line(u32),
}

/// a line drawn as its stations on a ticked track, the train's station filled, with tabs to switch line.
#[component]
pub fn TransitMap(props: TransitMapProps, cx: Scope<TransitMapEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            frame().tag(copy::TM_TAG()).variant(FrameVariant::Ruler)
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            segmented_nav().label(copy::TM_LINES()).items(props.lines).current(props.line).variant(SegmentedNavVariant::Open)
                                .on_change(move |i: &u32| cx.emit(TransitMapEvent::Line(*i)))
                        )
                        .child(
                            step_indicator().items(props.stations).value(props.value).step_label(copy::TM_STEP()).complete(copy::TM_PASSED()).current(copy::TM_HERE()).upcoming(copy::TM_AHEAD())
                                .variant(Prop::bind(move || match props.variant.get() { TransitMapVariant::Stops => StepIndicatorVariant::Stops, TransitMapVariant::Numbered => StepIndicatorVariant::Numbered }))
                        )
                )
        })
    })
}
