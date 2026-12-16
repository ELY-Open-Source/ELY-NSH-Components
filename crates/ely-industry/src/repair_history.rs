//! 2220 RepairHistory: what has been done to an asset: each repair with its date and the work done, on a rail with the latest marked. (compose 247baaca)

use ely_nsh_base::{HeadingVariant, StackVariant, TimelineVariant, heading, stack, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RepairHistory`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RepairHistoryProps {
    /// Each repair.
    #[prop(default)]
    pub repairs: Prop<Vec<SharedString>>,
    /// Each repair's date.
    #[prop(default)]
    pub dates: Prop<Vec<SharedString>>,
    /// The work done in each.
    #[prop(default)]
    pub notes: Prop<Vec<SharedString>>,
    /// A rail or a ledger.
    #[prop(default)]
    pub variant: Prop<RepairHistoryVariant>,
}

/// The looks of [`RepairHistory`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RepairHistoryVariant {
    /// A rail.
    #[default]
    Rail,
    /// A ledger.
    Ledger,
}

/// What a [`RepairHistory`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RepairHistoryEvent {
    /// A repair was opened.
    #[args(repair)]
    Open(u32),
}

/// what has been done to an asset: each repair with its date and the work done, on a rail with the latest marked.
#[component]
pub fn RepairHistory(props: RepairHistoryProps, cx: Scope<RepairHistoryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::RH_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    timeline().label(copy::RH_TITLE()).events(props.repairs).times(props.dates).details(props.notes).now(copy::RH_LATEST()).current(0u32)
                        .variant(Prop::bind(move || match props.variant.get() { RepairHistoryVariant::Rail => TimelineVariant::Rail, RepairHistoryVariant::Ledger => TimelineVariant::Ledger }))
                        .on_select(move |i: &u32| cx.emit(RepairHistoryEvent::Open(*i)))
                )
        })
    })
}
