//! 1003 BehaviorTracker: logging conduct in class: the student picked, keys for the praised and the flagged behaviours, the points this week as bars, and the log of what was recorded and when. (compose 06b0671c)

use ely_nsh_base::{ActivityLogVariant, Size, SparklineVariant, StackVariant, activity_log, button_group, segmented_control, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BehaviorTracker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BehaviorTrackerProps {
    /// The class.
    #[prop(default)]
    pub students: Prop<Vec<SharedString>>,
    /// The picked student's points each day this week.
    #[prop(default)]
    pub week: Prop<Vec<f64>>,
    /// Who each log entry is about.
    #[prop(default)]
    pub actors: Prop<Vec<SharedString>>,
    /// What was recorded.
    #[prop(default)]
    pub actions: Prop<Vec<SharedString>>,
    /// When.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Ledger or lines.
    #[prop(default)]
    pub variant: Prop<BehaviorTrackerVariant>,
}

/// The looks of [`BehaviorTracker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BehaviorTrackerVariant {
    /// A ledger.
    #[default]
    Ledger,
    /// Lines.
    Lines,
}

/// What a [`BehaviorTracker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BehaviorTrackerEvent {
    /// A student was picked.
    #[args(student)]
    Pick(u32),
    /// A behaviour was recorded; praise first, then flags.
    #[args(student, behaviour)]
    Log(u32, u32),
}

/// logging conduct in class: the student picked, keys for the praised and the flagged behaviours, the points this week as bars, and the log of what was recorded and when.
#[component]
pub fn BehaviorTracker(props: BehaviorTrackerProps, cx: Scope<BehaviorTrackerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let who = signal(0u32);
            let praise = split(copy::BT_PRAISE()).len() as u32;
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::BT_STUDENT()).items(props.students).value(Prop::bind(move || who.get())).size(Size::Small)
                        .on_change(move |i: &u32| { who.set(*i); cx.emit(BehaviorTrackerEvent::Pick(*i)) })
                )
                .child(
                    button_group().label(copy::BT_PRAISE_LABEL()).items(split(copy::BT_PRAISE())).size(Size::Small).on_press(move |i: &u32| cx.emit(BehaviorTrackerEvent::Log(who.get(), *i)))
                )
                .child(
                    button_group().label(copy::BT_FLAG_LABEL()).items(split(copy::BT_FLAGS())).size(Size::Small).on_press(move |i: &u32| cx.emit(BehaviorTrackerEvent::Log(who.get(), praise + *i)))
                )
                .child(
                    sparkline().label(copy::BT_WEEK()).values(props.week).unit(copy::BT_UNIT()).variant(SparklineVariant::Bars).size(Size::Small)
                )
                .child(
                    activity_log().label(copy::BT_LOG()).actors(props.actors).actions(props.actions).kinds(split(copy::BT_KINDS())).times(props.times).labels(split(copy::BT_LOG_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { BehaviorTrackerVariant::Ledger => ActivityLogVariant::Ledger, BehaviorTrackerVariant::Lines => ActivityLogVariant::Lines }))
                )
        })
    })
}
