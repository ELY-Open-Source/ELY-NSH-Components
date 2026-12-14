//! 0736 CrossDockBoard: goods passing straight through: flows from inbound to outbound doors drawn as bands, and the transfers in a table that opens each. (compose ad5a89da)

use ely_nsh_base::{DataTableVariant, SankeyChartVariant, Size, StackVariant, data_table, sankey_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CrossDockBoard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CrossDockBoardProps {
    /// The inbound then outbound doors.
    #[prop(default)]
    pub nodes: Prop<Vec<SharedString>>,
    /// Each flow: from door, to door, pallets.
    #[prop(default)]
    pub links: Prop<Vec<Vec<f64>>>,
    /// Each transfer: pallet, from, to, leaves.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Flowing or ruled bands.
    #[prop(default)]
    pub variant: Prop<CrossDockBoardVariant>,
}

/// The looks of [`CrossDockBoard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CrossDockBoardVariant {
    /// Flowing bands.
    #[default]
    Flow,
    /// Ruled bands.
    Ruled,
}

/// What a [`CrossDockBoard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CrossDockBoardEvent {
    /// A transfer was opened.
    #[args(transfer)]
    Open(u32),
}

/// goods passing straight through: flows from inbound to outbound doors drawn as bands, and the transfers in a table that opens each.
#[component]
pub fn CrossDockBoard(props: CrossDockBoardProps, cx: Scope<CrossDockBoardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    sankey_chart().label(copy::XD_FLOWS()).nodes(props.nodes).links(props.links).unit(copy::XD_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { CrossDockBoardVariant::Flow => SankeyChartVariant::Flow, CrossDockBoardVariant::Ruled => SankeyChartVariant::Ruled }))
                )
                .child(
                    data_table().label(copy::XD_TABLE()).columns(split(copy::XD_COLUMNS())).rows(props.rows).empty(copy::XD_EMPTY()).variant(DataTableVariant::Ledger).size(Size::Small)
                        .on_select(move |i: &u32| cx.emit(CrossDockBoardEvent::Open(*i)))
                )
        })
    })
}
