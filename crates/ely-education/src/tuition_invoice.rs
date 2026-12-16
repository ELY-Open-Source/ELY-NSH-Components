//! 1010 TuitionInvoice: a term's fees: who and which term it is for and its number, each charge and discount, the balance, the plan's instalments on a step line, and keys to pay or download. (compose 06b0671c)

use ely_nsh_base::{DataTableVariant, DescriptionListVariant, Size, StackVariant, StatCardVariant, StepIndicatorVariant, button_group, data_table, description_list, stack, stat_card, step_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TuitionInvoice`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TuitionInvoiceProps {
    /// Student, term, invoice number and due date.
    #[prop(default)]
    pub facts: Prop<Vec<SharedString>>,
    /// Each charge: item, amount.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// The balance due.
    #[prop(default)]
    pub balance: Prop<SharedString>,
    /// The payment plan's instalments.
    #[prop(default)]
    pub instalments: Prop<Vec<SharedString>>,
    /// How many instalments are paid.
    #[prop(default)]
    pub paid: Prop<u32>,
    /// Plate or ink balance.
    #[prop(default)]
    pub variant: Prop<TuitionInvoiceVariant>,
}

/// The looks of [`TuitionInvoice`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TuitionInvoiceVariant {
    /// A plate.
    #[default]
    Plate,
    /// Ink.
    Ink,
}

/// What a [`TuitionInvoice`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TuitionInvoiceEvent {
    /// Pay (0) or download (1) was pressed.
    #[args(key)]
    Action(u32),
}

/// a term's fees: who and which term it is for and its number, each charge and discount, the balance, the plan's instalments on a step line, and keys to pay or download.
#[component]
pub fn TuitionInvoice(props: TuitionInvoiceProps, cx: Scope<TuitionInvoiceEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    description_list().title(copy::TI_TITLE()).terms(split(copy::TI_TERMS())).details(props.facts).variant(DescriptionListVariant::Cells)
                )
                .child(
                    data_table().label(copy::TI_CHARGES()).columns(split(copy::TI_COLUMNS())).rows(props.rows).empty(copy::TI_EMPTY()).sort(copy::TI_SORT()).variant(DataTableVariant::Ledger).size(Size::Small)
                )
                .child(
                    stat_card().label(copy::TI_BALANCE()).value(props.balance).period(copy::TI_PERIOD())
                        .variant(Prop::bind(move || match props.variant.get() { TuitionInvoiceVariant::Plate => StatCardVariant::Plate, TuitionInvoiceVariant::Ink => StatCardVariant::Ink }))
                )
                .child(
                    step_indicator().items(props.instalments).value(props.paid).step_label(copy::TI_STEP()).complete(copy::TI_PAID()).current(copy::TI_NEXT()).upcoming(copy::TI_LATER()).variant(StepIndicatorVariant::Stops).size(Size::Small)
                )
                .child(
                    button_group().label(copy::TI_ACTIONS()).items(split(copy::TI_KEYS())).on_press(move |i: &u32| cx.emit(TuitionInvoiceEvent::Action(*i)))
                )
        })
    })
}
