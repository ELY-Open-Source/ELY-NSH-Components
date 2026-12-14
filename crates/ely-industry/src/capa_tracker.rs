//! 2248 CapaTracker: corrective and preventive actions: open, overdue and closed as tabs with counts, and each action's number, problem, owner and due date in a table. (compose 0b56c0d9)

use ely_nsh_base::{HeadingVariant, SegmentedNavVariant, Size, StackVariant, data_table, heading, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CapaTracker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CapaTrackerProps {
    /// Each action: number, problem, owner, due.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Open, overdue and closed counts.
    #[prop(default)]
    pub counts: Prop<Vec<SharedString>>,
    /// The tab shown.
    #[prop(default)]
    pub view: Prop<u32>,
    /// A strip or open tabs.
    #[prop(default)]
    pub variant: Prop<CapaTrackerVariant>,
}

/// The looks of [`CapaTracker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CapaTrackerVariant {
    /// A strip.
    #[default]
    Strip,
    /// Open tabs.
    Open,
}

/// What a [`CapaTracker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CapaTrackerEvent {
    /// The tab changed.
    #[args(view)]
    View(u32),
    /// An action was opened.
    #[args(action)]
    Open(u32),
}

/// corrective and preventive actions: open, overdue and closed as tabs with counts, and each action's number, problem, owner and due date in a table.
#[component]
pub fn CapaTracker(props: CapaTrackerProps, cx: Scope<CapaTrackerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::CA_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    segmented_nav().label(copy::CA_VIEWS()).items(split(copy::CA_VIEW_NAMES())).counts(props.counts).current(props.view)
                        .variant(Prop::bind(move || match props.variant.get() { CapaTrackerVariant::Strip => SegmentedNavVariant::Strip, CapaTrackerVariant::Open => SegmentedNavVariant::Open }))
                        .on_change(move |i: &u32| cx.emit(CapaTrackerEvent::View(*i)))
                )
                .child(
                    data_table().label(copy::CA_TITLE()).columns(split(copy::CA_COLUMNS())).rows(props.rows).empty(copy::CA_EMPTY()).sort(copy::CA_SORT()).size(Size::Small)
                        .on_select(move |i: &u32| cx.emit(CapaTrackerEvent::Open(*i)))
                )
        })
    })
}
