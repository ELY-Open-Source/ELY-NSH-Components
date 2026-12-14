//! 0446 TradeSurveillanceList: trades flagged by surveillance rules, the rules filtered on chips and the open alerts counted on a badge. (compose b5d59089)

use ely_nsh_base::{BadgeVariant, DataTableVariant, Size, StackVariant, badge, chip_select, data_table, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TradeSurveillanceList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TradeSurveillanceListProps {
    /// Time, trader, symbol, rule and score per alert.
    #[prop(default)]
    pub alerts: Prop<Vec<Vec<SharedString>>>,
    /// Alerts still open.
    #[prop(default)]
    pub open: Prop<u32>,
    /// Striped or ledger rows.
    #[prop(default)]
    pub variant: Prop<TradeSurveillanceListVariant>,
    /// The row height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`TradeSurveillanceList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TradeSurveillanceListVariant {
    /// Striped rows.
    #[default]
    Striped,
    /// Ruled ledger rows.
    Ledger,
}

/// What a [`TradeSurveillanceList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TradeSurveillanceListEvent {
    /// The rule filter changed.
    #[args(rules)]
    Rules(Vec<String>),
    /// An alert was opened.
    #[args(index)]
    Select(u32),
}

/// trades flagged by surveillance rules, the rules filtered on chips and the open alerts counted on a badge.
#[component]
pub fn TradeSurveillanceList(props: TradeSurveillanceListProps, cx: Scope<TradeSurveillanceListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column).size(props.size)
                .child(
                    stack().variant(StackVariant::Row).size(props.size)
                        .child(
                            chip_select().label(copy::SV_RULES()).items(split(copy::SV_RULE_NAMES())).size(props.size).on_change(move |r: &Vec<String>| cx.emit(TradeSurveillanceListEvent::Rules(r.clone())))
                        )
                        .child(
                            badge().label(Prop::bind(move || SharedString::from(copy::SV_OPEN().replace("{n}", &props.open.get().to_string())))).variant(BadgeVariant::Live).size(props.size)
                        )
                )
                .child(
                    data_table().label(copy::SV_TITLE()).columns(split(copy::SV_COLUMNS())).rows(props.alerts).empty(copy::SV_EMPTY()).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { TradeSurveillanceListVariant::Striped => DataTableVariant::Striped, TradeSurveillanceListVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| cx.emit(TradeSurveillanceListEvent::Select(*i)))
                )
        })
    })
}
