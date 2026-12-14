//! 0411 TaxLotTable: a holding's tax lots with acquired date, cost and gain, short or long term on a tag; lots to sell are ticked and summed. (compose b5d59089)

use ely_nsh_base::{BadgeVariant, DataTableVariant, NumberDisplayVariant, Size, StackVariant, badge, data_table, number_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TaxLotTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TaxLotTableProps {
    /// Acquired, quantity, cost, value, gain and term per lot.
    #[prop(default)]
    pub lots: Prop<Vec<Vec<SharedString>>>,
    /// Gain per lot, to sum the ticked ones.
    #[prop(default)]
    pub gains: Prop<Vec<f64>>,
    /// Ledger or outline rows.
    #[prop(default)]
    pub variant: Prop<TaxLotTableVariant>,
    /// The row height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`TaxLotTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TaxLotTableVariant {
    /// Ruled ledger rows.
    #[default]
    Ledger,
    /// Outlined rows.
    Outline,
}

/// What a [`TaxLotTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TaxLotTableEvent {
    /// The lots to sell were picked.
    #[args(lots)]
    Pick(Vec<u32>),
}

/// a holding's tax lots with acquired date, cost and gain, short or long term on a tag; lots to sell are ticked and summed.
#[component]
pub fn TaxLotTable(props: TaxLotTableProps, cx: Scope<TaxLotTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let picked = signal(Vec::<u32>::new());
            let sum = move || picked.with(|p| p.iter().map(|i| props.gains.with(|g| g.get(*i as usize).copied().unwrap_or_default())).sum::<f64>());
            stack().variant(StackVariant::Column).size(props.size)
                .child(
                    data_table().label(copy::TL_TITLE()).columns(ely_nsh_base::copy::parts(copy::TL_COLUMNS()).into_iter().map(SharedString::from).collect::<Vec<_>>()).rows(props.lots).empty(copy::TL_EMPTY()).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { TaxLotTableVariant::Ledger => DataTableVariant::Ledger, TaxLotTableVariant::Outline => DataTableVariant::Outline }))
                        .on_select(move |i: &u32| { picked.update(|p| if let Some(at) = p.iter().position(|x| x == i) { p.remove(at); } else { p.push(*i); }); cx.emit(TaxLotTableEvent::Pick(picked.get())); })
                )
                .child(
                    stack().variant(StackVariant::Row).size(props.size)
                        .child(
                            badge().label(Prop::bind(move || SharedString::from(copy::TL_PICKED().replace("{n}", &picked.with(Vec::len).to_string())))).variant(BadgeVariant::Outline).size(props.size)
                        )
                        .child(
                            number_display().label(copy::TL_GAIN()).value(Prop::bind(sum)).decimals(2u32).variant(NumberDisplayVariant::Delta).size(props.size)
                        )
                )
        })
    })
}
