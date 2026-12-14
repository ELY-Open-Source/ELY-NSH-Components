//! 2363 PpaContracts: power purchase agreements: a view by status with counts, and each contract with its counterparty, volume, price and term, to open. (compose df1b3680)

use ely_nsh_base::{ListVariant, SegmentedNavVariant, StackVariant, list, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PpaContracts`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PpaContractsProps {
    /// Contracts in each status.
    #[prop(default)]
    pub counts: Prop<Vec<SharedString>>,
    /// The status shown.
    #[prop(default)]
    pub view: Prop<u32>,
    /// Each contract shown.
    #[prop(default)]
    pub contracts: Prop<Vec<SharedString>>,
    /// Each one's counterparty, volume, price and term.
    #[prop(default)]
    pub terms: Prop<Vec<SharedString>>,
    /// Rows or an index.
    #[prop(default)]
    pub variant: Prop<PpaContractsVariant>,
}

/// The looks of [`PpaContracts`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PpaContractsVariant {
    /// Rows.
    #[default]
    Rows,
    /// An index.
    Index,
}

/// What a [`PpaContracts`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PpaContractsEvent {
    /// The status shown changed.
    #[args(status)]
    View(u32),
    /// A contract was opened.
    #[args(contract)]
    Open(u32),
}

/// power purchase agreements: a view by status with counts, and each contract with its counterparty, volume, price and term, to open.
#[component]
pub fn PpaContracts(props: PpaContractsProps, cx: Scope<PpaContractsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::PA_VIEWS()).items(split(copy::PA_STATUSES())).counts(props.counts).current(props.view).variant(SegmentedNavVariant::Strip)
                        .on_change(move |i: &u32| cx.emit(PpaContractsEvent::View(*i)))
                )
                .child(
                    list().label(copy::PA_TITLE()).items(props.contracts).descriptions(props.terms).empty(copy::PA_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { PpaContractsVariant::Rows => ListVariant::Rows, PpaContractsVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| cx.emit(PpaContractsEvent::Open(*i)))
                )
        })
    })
}
