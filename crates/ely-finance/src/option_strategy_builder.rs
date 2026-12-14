//! 0384 OptionStrategyBuilder: option legs from a strategy preset, the payoff at expiry drawn across prices and the maximum profit, loss and breakeven read off it. (compose b5d59089)

use ely_nsh_base::{DataTableVariant, LineChartVariant, PanelVariant, Size, data_table, dropdown_menu, kpi_strip, line_chart, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OptionStrategyBuilder`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OptionStrategyBuilderProps {
    /// The underlying's price.
    #[prop(default)]
    pub price: Prop<f64>,
    /// Per leg: kind (1 call, -1 put), strike, quantity (negative sells) and premium.
    #[prop(default)]
    pub legs: Prop<Vec<Vec<f64>>>,
    /// The preset shown.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Line or area payoff.
    #[prop(default)]
    pub variant: Prop<OptionStrategyBuilderVariant>,
}

/// The looks of [`OptionStrategyBuilder`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OptionStrategyBuilderVariant {
    /// The payoff as a line.
    #[default]
    Line,
    /// The payoff filled.
    Area,
}

/// What a [`OptionStrategyBuilder`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OptionStrategyBuilderEvent {
    /// Another preset was picked.
    #[args(index)]
    Preset(u32),
}

/// option legs from a strategy preset, the payoff at expiry drawn across prices and the maximum profit, loss and breakeven read off it.
#[component]
pub fn OptionStrategyBuilder(props: OptionStrategyBuilderProps, cx: Scope<OptionStrategyBuilderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let preset = signal(0u32);
            effect(move || preset.set(props.value.get()));
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let grid = move || { let p = props.price.get(); (0..=20).map(|k| p * (0.8 + 0.02 * k as f64)).collect::<Vec<_>>() };
            let payoff = move || props.legs.with(|legs| grid().into_iter().map(|s| legs.iter().map(|l| {
                let (kind, strike, qty, premium) = (l[0], l[1], l[2], l[3]);
                qty * ((if kind > 0.0 { s - strike } else { strike - s }).max(0.0) - premium)
            }).sum::<f64>()).collect::<Vec<_>>());
            let rows = move || props.legs.with(|legs| legs.iter().map(|l| vec![
                SharedString::from(if l[2] < 0.0 { copy::SB_SELL() } else { copy::SB_BUY() }), SharedString::from(if l[0] > 0.0 { copy::SB_CALL() } else { copy::SB_PUT() }),
                format!("{:.2}", l[1]).into(), format!("{}", l[2].abs()).into(), format!("{:.2}", l[3]).into(),
            ]).collect::<Vec<_>>());
            let stats = move || { let p = payoff(); let (hi, lo) = p.iter().fold((f64::MIN, f64::MAX), |(h, l), v| (h.max(*v), l.min(*v)));
                let even = grid().into_iter().zip(p.windows(2)).find(|(_, w)| w[0].signum() != w[1].signum()).map(|(s, _)| format!("{s:.2}")).unwrap_or_default();
                vec![format!("{hi:.2}").into(), format!("{lo:.2}").into(), even.into()] };
            panel().title(copy::SB_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    dropdown_menu().label(copy::SB_PRESET()).trigger(copy::SB_PRESET()).items(split(copy::SB_PRESETS())).value(Prop::bind(move || preset.get())).size(Size::Small)
                        .on_change(move |i: &u32| { preset.set(*i); cx.emit(OptionStrategyBuilderEvent::Preset(*i)); })
                )
                .child(
                    data_table().label(copy::SB_LEGS()).columns(split(copy::SB_COLUMNS())).rows(Prop::bind(rows)).size(Size::Small).variant(DataTableVariant::Ledger)
                )
                .child(
                    line_chart().label(copy::SB_PAYOFF()).series(split(copy::SB_SERIES())).unit(copy::SB_UNIT())
                        .values(Prop::bind(move || vec![payoff()])).ticks(Prop::bind(move || grid().iter().map(|s| SharedString::from(format!("{s:.0}"))).collect::<Vec<_>>()))
                        .variant(Prop::bind(move || match props.variant.get() { OptionStrategyBuilderVariant::Line => LineChartVariant::Line, OptionStrategyBuilderVariant::Area => LineChartVariant::Area }))
                )
                .child(
                    kpi_strip().label(copy::SB_STATS()).items(split(copy::SB_STAT_NAMES())).values(Prop::bind(stats))
                )
        })
    })
}
