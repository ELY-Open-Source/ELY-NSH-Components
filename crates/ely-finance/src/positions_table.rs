//! 0400 PositionsTable: open positions with cost, market value and unrealised P&L, a segmented switch between all, long and short. (compose b5d59089)

use ely_nsh_base::{DataTableVariant, Size, StackVariant, data_table, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PositionsTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PositionsTableProps {
    /// Symbol, side, quantity, average cost, last, value and P&L per position.
    #[prop(default)]
    pub positions: Prop<Vec<Vec<SharedString>>>,
    /// The filter: all, long or short.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Ledger or striped rows.
    #[prop(default)]
    pub variant: Prop<PositionsTableVariant>,
    /// The row height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`PositionsTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PositionsTableVariant {
    /// Ruled ledger rows.
    #[default]
    Ledger,
    /// Striped rows.
    Striped,
}

/// What a [`PositionsTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PositionsTableEvent {
    /// A position was opened, by its index among all positions.
    #[args(index)]
    Select(u32),
}

/// open positions with cost, market value and unrealised P&L, a segmented switch between all, long and short.
#[component]
pub fn PositionsTable(props: PositionsTableProps, cx: Scope<PositionsTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let filter = signal(0u32);
            effect(move || filter.set(props.value.get()));
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let sides = || [copy::PT_LONG(), copy::PT_SHORT()];
            let kept = move || props.positions.with(|p| p.iter().enumerate().filter(|(_, r)| filter.get() == 0 || r.get(1).map(|s| s.as_str()) == Some(sides()[filter.get() as usize - 1].as_str())).map(|(i, _)| i).collect::<Vec<_>>());
            stack().variant(StackVariant::Column).size(props.size)
                .child(
                    segmented_control().label(copy::PT_FILTER()).items(split(copy::PT_FILTERS())).value(Prop::bind(move || filter.get())).size(props.size)
                        .on_change(move |i: &u32| filter.set(*i))
                )
                .child(
                    data_table().label(copy::PT_TITLE()).columns(split(copy::PT_COLUMNS())).empty(copy::PT_EMPTY()).size(props.size)
                        .rows(Prop::bind(move || props.positions.with(|p| kept().into_iter().map(|i| p[i].clone()).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { PositionsTableVariant::Ledger => DataTableVariant::Ledger, PositionsTableVariant::Striped => DataTableVariant::Striped }))
                        .on_select(move |i: &u32| cx.emit(PositionsTableEvent::Select(kept().get(*i as usize).copied().unwrap_or_default() as u32)))
                )
        })
    })
}
