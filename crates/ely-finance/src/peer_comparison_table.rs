//! 0425 PeerComparisonTable: a company beside its peers metric by metric, the subject column marked; a press focuses another peer. (compose b5d59089)

use ely_nsh_base::{ComparisonVariant, comparison};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PeerComparisonTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PeerComparisonTableProps {
    /// The subject first, then its peers.
    #[prop(default)]
    pub peers: Prop<Vec<SharedString>>,
    /// Per metric, one value per company.
    #[prop(default)]
    pub values: Prop<Vec<Vec<SharedString>>>,
    /// The focused company.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Table or columns.
    #[prop(default)]
    pub variant: Prop<PeerComparisonTableVariant>,
}

/// The looks of [`PeerComparisonTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PeerComparisonTableVariant {
    /// A table.
    #[default]
    Table,
    /// Side-by-side columns.
    Columns,
}

/// What a [`PeerComparisonTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PeerComparisonTableEvent {
    /// A peer was focused.
    #[args(index)]
    Select(u32),
}

/// a company beside its peers metric by metric, the subject column marked; a press focuses another peer.
#[component]
pub fn PeerComparisonTable(props: PeerComparisonTableProps, cx: Scope<PeerComparisonTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            comparison().label(copy::PC2_TITLE()).products(props.peers).features(ely_nsh_base::copy::parts(copy::PC2_METRICS()).into_iter().map(SharedString::from).collect::<Vec<_>>()).values(props.values).pick(props.value)
                .recommended(copy::PC2_SUBJECT())
                .variant(Prop::bind(move || match props.variant.get() { PeerComparisonTableVariant::Table => ComparisonVariant::Table, PeerComparisonTableVariant::Columns => ComparisonVariant::Columns }))
                .on_select(move |i: &u32| cx.emit(PeerComparisonTableEvent::Select(*i)))
        })
    })
}
