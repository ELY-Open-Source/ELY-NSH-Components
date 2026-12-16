//! 0484 NetWorthCard: net worth with its change and trend, assets and liabilities beside it, and how much of the assets the debts take. (compose e926d1c2)

use ely_nsh_base::{ProgressBarVariant, StackVariant, StatCardVariant, kpi_strip, progress_bar, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NetWorthCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NetWorthCardProps {
    /// What is owned.
    #[prop(default)]
    pub assets: Prop<f64>,
    /// What is owed.
    #[prop(default)]
    pub liabilities: Prop<f64>,
    /// The change over the period, signed.
    #[prop(default)]
    pub change: Prop<SharedString>,
    /// Net worth over the period, oldest first.
    #[prop(default)]
    pub trend: Prop<Vec<f32>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Plate or ink card.
    #[prop(default)]
    pub variant: Prop<NetWorthCardVariant>,
}

/// The looks of [`NetWorthCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NetWorthCardVariant {
    /// A plate card.
    #[default]
    Plate,
    /// An inverted card.
    Ink,
}

/// net worth with its change and trend, assets and liabilities beside it, and how much of the assets the debts take.
#[component]
pub fn NetWorthCard(props: NetWorthCardProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let money = move |v: f64| SharedString::from(format!("{v:.2} {}", props.currency.get()));
            stack().variant(StackVariant::Column)
                .child(
                    stat_card().label(copy::NW_TITLE()).value(Prop::bind(move || money(props.assets.get() - props.liabilities.get()))).delta(props.change).up(copy::NW_UP()).down(copy::NW_DOWN()).period(copy::NW_PERIOD()).trend(props.trend)
                        .variant(Prop::bind(move || match props.variant.get() { NetWorthCardVariant::Plate => StatCardVariant::Plate, NetWorthCardVariant::Ink => StatCardVariant::Ink }))
                )
                .child(
                    kpi_strip().label(copy::NW_SPLIT()).items(split(copy::NW_SIDES())).values(Prop::bind(move || vec![money(props.assets.get()), money(props.liabilities.get())]))
                )
                .child(
                    progress_bar().label(copy::NW_RATIO()).format(copy::NW_RATIO_VALUE()).variant(ProgressBarVariant::Scan)
                        .value(Prop::bind(move || if props.assets.get() > 0.0 { (props.liabilities.get() / props.assets.get() * 100.0).min(100.0) } else { 100.0 }))
                )
        })
    })
}
