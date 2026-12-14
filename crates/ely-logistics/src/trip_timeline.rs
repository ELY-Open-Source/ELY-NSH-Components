//! 0767 TripTimeline: one trip's stops as steps with planned and actual times, the distance driven on a bar, a stop picked to jump to it. (compose ad5a89da)

use ely_nsh_base::{ProgressBarVariant, StackVariant, StepsNavVariant, progress_bar, stack, steps_nav};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TripTimeline`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TripTimelineProps {
    /// The stops.
    #[prop(default)]
    pub stops: Prop<Vec<SharedString>>,
    /// Planned and actual time at each.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// The stop the truck is at.
    #[prop(default)]
    pub at: Prop<u32>,
    /// Share of the distance driven, 0 to 1.
    #[prop(default)]
    pub driven: Prop<f64>,
    /// A column or row of steps.
    #[prop(default)]
    pub variant: Prop<TripTimelineVariant>,
}

/// The looks of [`TripTimeline`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TripTimelineVariant {
    /// A column.
    #[default]
    Column,
    /// A row.
    Row,
}

/// What a [`TripTimeline`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TripTimelineEvent {
    /// A stop was picked.
    #[args(stop)]
    Select(u32),
}

/// one trip's stops as steps with planned and actual times, the distance driven on a bar, a stop picked to jump to it.
#[component]
pub fn TripTimeline(props: TripTimelineProps, cx: Scope<TripTimelineEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    progress_bar().label(copy::TT_DRIVEN()).value(Prop::bind(move || props.driven.get() * 100.0)).format(copy::TT_FORMAT()).variant(ProgressBarVariant::Scan)
                )
                .child(
                    steps_nav().label(copy::TT_LABEL()).steps(props.stops).descriptions(props.times).current(props.at).step(copy::TT_STEP()).done(copy::TT_DONE())
                        .variant(Prop::bind(move || match props.variant.get() { TripTimelineVariant::Column => StepsNavVariant::Column, TripTimelineVariant::Row => StepsNavVariant::Row }))
                        .on_change(move |i: &u32| cx.emit(TripTimelineEvent::Select(*i)))
                )
        })
    })
}
