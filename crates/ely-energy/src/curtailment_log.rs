//! 2328 CurtailmentLog: curtailment: the energy lost in total, and each curtailment with when, how long, the energy lost and why, each to open. (compose df1b3680)

use ely_nsh_base::{DataTableVariant, NumberDisplayVariant, StackVariant, data_table, number_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CurtailmentLog`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CurtailmentLogProps {
    /// When each began.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// How long each lasted.
    #[prop(default)]
    pub durations: Prop<Vec<SharedString>>,
    /// The energy each lost, in MWh.
    #[prop(default)]
    pub lost: Prop<Vec<f64>>,
    /// Why each happened.
    #[prop(default)]
    pub reasons: Prop<Vec<SharedString>>,
    /// Striped or a ledger.
    #[prop(default)]
    pub variant: Prop<CurtailmentLogVariant>,
}

/// The looks of [`CurtailmentLog`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CurtailmentLogVariant {
    /// Striped.
    #[default]
    Striped,
    /// A ledger.
    Ledger,
}

/// What a [`CurtailmentLog`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CurtailmentLogEvent {
    /// An entry was opened.
    #[args(entry)]
    Open(u32),
}

/// curtailment: the energy lost in total, and each curtailment with when, how long, the energy lost and why, each to open.
#[component]
pub fn CurtailmentLog(props: CurtailmentLogProps, cx: Scope<CurtailmentLogEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let cell = |v: &Vec<SharedString>, i: usize| v.get(i).cloned().unwrap_or_default();
            let rows = move || props.times.with(|t| t.iter().enumerate().map(|(i, x)| vec![x.clone(), props.durations.with(|d| cell(d, i)),
              SharedString::from(format!("{:.1}", props.lost.with(|l| l.get(i).copied().unwrap_or(0.0)))), props.reasons.with(|r| cell(r, i))]).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    number_display().value(Prop::bind(move || props.lost.with(|l| l.iter().sum::<f64>()))).decimals(1).label(copy::CU_TOTAL()).unit(copy::CU_MWH()).variant(NumberDisplayVariant::Plain)
                )
                .child(
                    data_table().label(copy::CU_TITLE()).columns(split(copy::CU_COLUMNS())).rows(Prop::bind(rows)).empty(copy::CU_EMPTY()).sort(copy::CU_SORT())
                        .variant(Prop::bind(move || match props.variant.get() { CurtailmentLogVariant::Striped => DataTableVariant::Striped, CurtailmentLogVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| cx.emit(CurtailmentLogEvent::Open(*i)))
                )
        })
    })
}
