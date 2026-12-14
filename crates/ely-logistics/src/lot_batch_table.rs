//! 0743 LotBatchTable: stock by lot: each SKU's lots folded under it with quantity, made and expiry dates; lots on hold counted on a badge. (compose ad5a89da)

use ely_nsh_base::{BadgeVariant, StackVariant, TreeTableVariant, badge, stack, tree_table};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LotBatchTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LotBatchTableProps {
    /// Each row: SKU or lot, quantity, made, expires.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// 0 for a SKU, 1 for its lots.
    #[prop(default)]
    pub depths: Prop<Vec<u32>>,
    /// Lots on hold.
    #[prop(default)]
    pub held: Prop<u32>,
    /// A table or outline.
    #[prop(default)]
    pub variant: Prop<LotBatchTableVariant>,
}

/// The looks of [`LotBatchTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LotBatchTableVariant {
    /// A table.
    #[default]
    Table,
    /// An outline.
    Outline,
}

/// What a [`LotBatchTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LotBatchTableEvent {
    /// A row was opened.
    #[args(row)]
    Open(u32),
}

/// stock by lot: each SKU's lots folded under it with quantity, made and expiry dates; lots on hold counted on a badge.
#[component]
pub fn LotBatchTable(props: LotBatchTableProps, cx: Scope<LotBatchTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let hold = move || SharedString::from(copy::LB_HELD().replace("{n}", &props.held.get().to_string()));
            stack().variant(StackVariant::Column)
                .child(
                    badge().label(Prop::bind(hold)).announce(Prop::bind(hold)).variant(Prop::bind(move || if props.held.get() > 0 { BadgeVariant::Accent } else { BadgeVariant::Outline }))
                )
                .child(
                    tree_table().label(copy::LB_LABEL()).columns(split(copy::LB_COLUMNS())).rows(props.rows).depths(props.depths)
                        .variant(Prop::bind(move || match props.variant.get() { LotBatchTableVariant::Table => TreeTableVariant::Table, LotBatchTableVariant::Outline => TreeTableVariant::Outline }))
                        .on_select(move |i: &u32| cx.emit(LotBatchTableEvent::Open(*i)))
                )
        })
    })
}
