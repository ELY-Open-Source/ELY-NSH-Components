//! 1155 ChurnRiskList: accounts likely to leave: a risk floor dragged on a slider, the revenue at risk above it, and the accounts ranked by risk with revenue and last seen. (compose 3f0af7ff)

use ely_nsh_base::{DataTableVariant, NumberDisplayVariant, NumberRange, Size, StackVariant, data_table, number_display, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChurnRiskList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChurnRiskListProps {
    /// The accounts.
    #[prop(default)]
    pub accounts: Prop<Vec<SharedString>>,
    /// Each account's monthly revenue.
    #[prop(default)]
    pub revenue: Prop<Vec<f64>>,
    /// Each account's risk of leaving, 0 to 100.
    #[prop(default)]
    pub risk: Prop<Vec<f64>>,
    /// When each was last active.
    #[prop(default)]
    pub seen: Prop<Vec<SharedString>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Outlined, striped or ledger table.
    #[prop(default)]
    pub variant: Prop<ChurnRiskListVariant>,
}

/// The looks of [`ChurnRiskList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChurnRiskListVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Striped.
    Striped,
    /// A ledger.
    Ledger,
}

/// What a [`ChurnRiskList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChurnRiskListEvent {
    /// An account was opened.
    #[args(account)]
    Open(u32),
}

/// accounts likely to leave: a risk floor dragged on a slider, the revenue at risk above it, and the accounts ranked by risk with revenue and last seen.
#[component]
pub fn ChurnRiskList(props: ChurnRiskListProps, cx: Scope<ChurnRiskListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let floor = signal(50.0f64);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let keep = move || { let mut k: Vec<usize> = props.risk.with(|r| r.iter().enumerate().filter(|(_, x)| **x >= floor.get()).map(|(i, _)| i).collect()); props.risk.with(|r| k.sort_by(|a, b| r[*b].total_cmp(&r[*a]))); k };
            let rows = move || keep().into_iter().map(|i| vec![props.accounts.with(|a| a.get(i).cloned().unwrap_or_default()), SharedString::from(format!("{:.0}%", props.risk.with(|r| r[i]))),
                SharedString::from(format!("{:.0} {}", props.revenue.with(|v| v.get(i).copied().unwrap_or(0.0)), props.currency.get())), props.seen.with(|s| s.get(i).cloned().unwrap_or_default())]).collect::<Vec<_>>();
            stack().variant(StackVariant::Column)
                .child(
                    slider().label(copy::CK_FLOOR()).format(copy::CK_FORMAT()).range(NumberRange::new(0.0, 100.0, 5.0)).value(Prop::bind(move || vec![floor.get()])).on_change(move |v: &Vec<f64>| { if let Some(x) = v.first() { floor.set(*x) } })
                )
                .child(
                    number_display().label(copy::CK_AT_RISK()).decimals(0).unit(props.currency).variant(NumberDisplayVariant::Plain)
                        .value(Prop::bind(move || props.revenue.with(|v| keep().into_iter().map(|i| v.get(i).copied().unwrap_or(0.0)).sum::<f64>())))
                )
                .child(
                    data_table().label(copy::CK_LABEL()).columns(split(copy::CK_COLUMNS())).rows(Prop::bind(rows)).empty(copy::CK_EMPTY()).sort(copy::CK_SORT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ChurnRiskListVariant::Outline => DataTableVariant::Outline, ChurnRiskListVariant::Striped => DataTableVariant::Striped, ChurnRiskListVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| { if let Some(at) = keep().get(*i as usize) { cx.emit(ChurnRiskListEvent::Open(*at as u32)) } })
                )
        })
    })
}
