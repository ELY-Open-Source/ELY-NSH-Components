//! 0779 CourierTaskList: a courier's deliveries for the day as rows that swipe to pin, report or drop, with how many are left on a badge. (compose ad5a89da)

use ely_nsh_base::{BadgeVariant, StackVariant, SwipeActionsVariant, badge, stack, swipe_actions};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CourierTaskList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CourierTaskListProps {
    /// Each delivery: recipient and parcel count.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// Each one's address and window.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Solid or plate actions.
    #[prop(default)]
    pub variant: Prop<CourierTaskListVariant>,
}

/// The looks of [`CourierTaskList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CourierTaskListVariant {
    /// Solid actions.
    #[default]
    Solid,
    /// Plate actions.
    Plates,
}

/// What a [`CourierTaskList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CourierTaskListEvent {
    /// A task was pinned.
    #[args(task)]
    Pin(u32),
    /// A problem was reported.
    #[args(task)]
    Report(u32),
    /// A task was dropped.
    #[args(task)]
    Drop(u32),
}

/// a courier's deliveries for the day as rows that swipe to pin, report or drop, with how many are left on a badge.
#[component]
pub fn CourierTaskList(props: CourierTaskListProps, cx: Scope<CourierTaskListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let left = move || SharedString::from(copy::CK_LEFT().replace("{n}", &props.titles.with(|t| t.len()).to_string()));
            stack().variant(StackVariant::Column)
                .child(
                    badge().label(Prop::bind(left)).announce(Prop::bind(left)).variant(BadgeVariant::Ink)
                )
                .child(
                    swipe_actions().label(copy::CK_LABEL()).titles(props.titles).details(props.details).labels(split(copy::CK_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { CourierTaskListVariant::Solid => SwipeActionsVariant::Solid, CourierTaskListVariant::Plates => SwipeActionsVariant::Plates }))
                        .on_pin(move |i: &u32| cx.emit(CourierTaskListEvent::Pin(*i)))
                        .on_export(move |i: &u32| cx.emit(CourierTaskListEvent::Report(*i)))
                        .on_delete(move |i: &u32| cx.emit(CourierTaskListEvent::Drop(*i)))
                )
        })
    })
}
