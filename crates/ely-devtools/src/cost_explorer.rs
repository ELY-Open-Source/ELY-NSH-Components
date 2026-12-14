//! 1247 CostExplorer: where cloud spend goes: a switch between periods, the total against the period before, spend per day stacked by service, and each service's share. (compose 849b3d11)

use ely_nsh_base::{BarChartVariant, PieChartVariant, Size, StackVariant, StatCardVariant, bar_chart, pie_chart, segmented_control, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CostExplorer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CostExplorerProps {
    /// The services.
    #[prop(default)]
    pub services: Prop<Vec<SharedString>>,
    /// The days.
    #[prop(default)]
    pub days: Prop<Vec<SharedString>>,
    /// Spend per service, one value per day.
    #[prop(default)]
    pub costs: Prop<Vec<Vec<f64>>>,
    /// The total the period before.
    #[prop(default)]
    pub previous: Prop<f64>,
    /// The currency's symbol.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Stacked or grouped bars.
    #[prop(default)]
    pub variant: Prop<CostExplorerVariant>,
}

/// The looks of [`CostExplorer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CostExplorerVariant {
    /// Stacked.
    #[default]
    Stacked,
    /// Grouped.
    Grouped,
}

/// What a [`CostExplorer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CostExplorerEvent {
    /// Another period was picked.
    #[args(period)]
    Period(u32),
}

/// where cloud spend goes: a switch between periods, the total against the period before, spend per day stacked by service, and each service's share.
#[component]
pub fn CostExplorer(props: CostExplorerProps, cx: Scope<CostExplorerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let period = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let total = move || props.costs.with(|c| c.iter().flatten().sum::<f64>());
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::CX_PERIOD()).items(split(copy::CX_PERIODS())).value(Prop::bind(move || period.get())).size(Size::Small)
                        .on_change(move |i: &u32| { period.set(*i); cx.emit(CostExplorerEvent::Period(*i)) })
                )
                .child(
                    stat_card().label(copy::CX_TOTAL()).up(copy::CX_UP()).down(copy::CX_DOWN()).period(copy::CX_BEFORE()).variant(StatCardVariant::Plate)
                        .value(Prop::bind(move || SharedString::from(format!("{}{:.2}", props.currency.get(), total()))))
                        .delta(Prop::bind(move || { let p = props.previous.get(); SharedString::from(if p > 0.0 { format!("{:+.1}%", (total() - p) / p * 100.0) } else { String::new() }) }))
                )
                .child(
                    bar_chart().label(copy::CX_DAILY()).series(props.services).values(props.costs).categories(props.days).unit(props.currency)
                        .variant(Prop::bind(move || match props.variant.get() { CostExplorerVariant::Stacked => BarChartVariant::Stacked, CostExplorerVariant::Grouped => BarChartVariant::Grouped }))
                )
                .child(
                    pie_chart().label(copy::CX_SHARE()).slices(props.services).unit(props.currency).total(copy::CX_SUM()).variant(PieChartVariant::Donut)
                        .values(Prop::bind(move || props.costs.with(|c| c.iter().map(|s| s.iter().sum::<f64>()).collect::<Vec<_>>())))
                )
        })
    })
}
