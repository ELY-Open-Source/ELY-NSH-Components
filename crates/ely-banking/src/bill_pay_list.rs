//! 0537 BillPayList: bills ticked off as cards with due dates and amounts, the ticked total read out, all paid with one key. (compose e926d1c2)

use ely_nsh_base::{ButtonVariant, CheckboxGroupVariant, StackVariant, button, checkbox_group, number_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BillPayList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BillPayListProps {
    /// Each bill's payee.
    #[prop(default)]
    pub bills: Prop<Vec<SharedString>>,
    /// Each bill's due date, as the caller writes it.
    #[prop(default)]
    pub dues: Prop<Vec<SharedString>>,
    /// Each bill's amount.
    #[prop(default)]
    pub amounts: Prop<Vec<f64>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Cards or a list.
    #[prop(default)]
    pub variant: Prop<BillPayListVariant>,
}

/// The looks of [`BillPayList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BillPayListVariant {
    /// Bills as cards.
    #[default]
    Card,
    /// Bills as a list.
    List,
}

/// What a [`BillPayList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BillPayListEvent {
    /// Paying the ticked bills was asked for.
    #[args(bills)]
    Pay(Vec<String>),
}

/// bills ticked off as cards with due dates and amounts, the ticked total read out, all paid with one key.
#[component]
pub fn BillPayList(props: BillPayListProps, cx: Scope<BillPayListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let ticked = signal(Vec::<String>::new());
            let total = move || props.bills.with(|b| b.iter().zip(props.amounts.get()).filter(|(name, _)| ticked.with(|t| t.iter().any(|x| x.as_str() == name.as_str()))).map(|(_, v)| v).sum::<f64>());
            stack().variant(StackVariant::Column)
                .child(
                    checkbox_group().label(copy::BP_LABEL()).items(props.bills).hints(props.dues)
                        .meta(Prop::bind(move || props.amounts.with(|a| a.iter().map(|v| SharedString::from(format!("{v:.2}"))).collect::<Vec<_>>())))
                        .value(Prop::bind(move || ticked.with(|t| t.iter().map(|s| SharedString::from(s.clone())).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { BillPayListVariant::Card => CheckboxGroupVariant::Card, BillPayListVariant::List => CheckboxGroupVariant::List }))
                        .on_change(move |v: &Vec<String>| ticked.set(v.clone()))
                )
                .child(
                    number_display().value(Prop::bind(total)).decimals(2).label(copy::BP_TOTAL()).unit(props.currency)
                )
                .child(
                    button().label(copy::BP_PAY()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || ticked.with(Vec::is_empty)))
                        .on_press(move || cx.emit(BillPayListEvent::Pay(ticked.get())))
                )
        })
    })
}
