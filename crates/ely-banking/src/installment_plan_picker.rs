//! 0526 InstallmentPlanPicker: a purchase turned into instalments: each plan's monthly payment, fee and total side by side, the cheapest marked, one picked. (compose e926d1c2)

use ely_nsh_base::{ComparisonVariant, StackVariant, comparison, number_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InstallmentPlanPicker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InstallmentPlanPickerProps {
    /// The purchase.
    #[prop(default)]
    pub amount: Prop<f64>,
    /// Each plan's length in months.
    #[prop(default)]
    pub months: Prop<Vec<u32>>,
    /// Each plan's monthly fee, in percent of the purchase.
    #[prop(default)]
    pub fees: Prop<Vec<f64>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// A table or columns.
    #[prop(default)]
    pub variant: Prop<InstallmentPlanPickerVariant>,
}

/// The looks of [`InstallmentPlanPicker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InstallmentPlanPickerVariant {
    /// A table.
    #[default]
    Table,
    /// Columns.
    Columns,
}

/// What a [`InstallmentPlanPicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InstallmentPlanPickerEvent {
    /// A plan was picked.
    #[args(index)]
    Select(u32),
}

/// a purchase turned into instalments: each plan's monthly payment, fee and total side by side, the cheapest marked, one picked.
#[component]
pub fn InstallmentPlanPicker(props: InstallmentPlanPickerProps, cx: Scope<InstallmentPlanPickerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let plan = move |i: usize| { let m = props.months.with(|v| v.get(i).copied().unwrap_or(1)).max(1) as f64; let f = props.fees.with(|v| v.get(i).copied().unwrap_or_default()); let fee = props.amount.get() * f / 100.0; (props.amount.get() / m + fee, fee * m) };
            let cells = move || {
                let n = props.months.with(Vec::len);
                vec![
                    (0..n).map(|i| SharedString::from(format!("{:.2}", plan(i).0))).collect::<Vec<_>>(),
                    (0..n).map(|i| SharedString::from(format!("{:.2}", plan(i).1))).collect::<Vec<_>>(),
                    (0..n).map(|i| SharedString::from(format!("{:.2}", props.amount.get() + plan(i).1))).collect::<Vec<_>>(),
                ]
            };
            let cheapest = move || (0..props.months.with(Vec::len)).min_by(|a, b| plan(*a).1.total_cmp(&plan(*b).1)).unwrap_or_default() as u32;
            stack().variant(StackVariant::Column)
                .child(
                    number_display().value(props.amount).decimals(2).label(copy::IP_AMOUNT()).unit(props.currency)
                )
                .child(
                    comparison().label(copy::IP_PLANS()).features(split(copy::IP_FEATURES())).values(Prop::bind(cells)).recommended(copy::IP_BEST()).pick(Prop::bind(cheapest))
                        .products(Prop::bind(move || props.months.with(|m| m.iter().map(|n| SharedString::from(copy::IP_PLAN().replace("{n}", &n.to_string()))).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { InstallmentPlanPickerVariant::Table => ComparisonVariant::Table, InstallmentPlanPickerVariant::Columns => ComparisonVariant::Columns }))
                        .on_select(move |i: &u32| cx.emit(InstallmentPlanPickerEvent::Select(*i)))
                )
        })
    })
}
