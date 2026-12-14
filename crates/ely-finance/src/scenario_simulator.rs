//! 0454 ScenarioSimulator: shocks to equities, rates and currencies on sliders, the portfolio's P&L recomputed as they move and split by asset class. (compose b5d59089)

use ely_nsh_base::{BarChartVariant, NumberDisplayVariant, NumberRange, PanelVariant, Size, bar_chart, number_display, panel, slider};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ScenarioSimulator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ScenarioSimulatorProps {
    /// Asset classes.
    #[prop(default)]
    pub classes: Prop<Vec<SharedString>>,
    /// Per class: P&L per 1% equity, per 1 bp rates and per 1% FX move.
    #[prop(default)]
    pub sensitivities: Prop<Vec<Vec<f64>>>,
    /// Ruled or ink panel.
    #[prop(default)]
    pub variant: Prop<ScenarioSimulatorVariant>,
}

/// The looks of [`ScenarioSimulator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ScenarioSimulatorVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An inverted panel.
    Ink,
}

/// shocks to equities, rates and currencies on sliders, the portfolio's P&L recomputed as they move and split by asset class.
#[component]
pub fn ScenarioSimulator(props: ScenarioSimulatorProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let shocks = [signal(vec![0.0f64]), signal(vec![0.0f64]), signal(vec![0.0f64])];
            let by_class = move || props.sensitivities.with(|s| s.iter().map(|row| (0..3).map(|k| row.get(k).copied().unwrap_or_default() * shocks[k].with(|v| v[0])).sum::<f64>()).collect::<Vec<_>>());
            let thumbs = vec![SharedString::from(copy::SC_SHOCK())];
            panel().title(copy::SC_TITLE())
                .variant(Prop::bind(move || match props.variant.get() { ScenarioSimulatorVariant::Ruled => PanelVariant::Ruled, ScenarioSimulatorVariant::Ink => PanelVariant::Ink }))
                .child(
                    slider().label(copy::SC_EQUITY()).format(copy::SC_PERCENT()).thumbs(thumbs.clone()).value(Prop::bind(move || shocks[0].get())).range(NumberRange::new(-40.0, 40.0, 1.0)).on_change(move |v: &Vec<f64>| shocks[0].set(v.clone()))
                )
                .child(
                    slider().label(copy::SC_RATES()).format(copy::SC_BP()).thumbs(thumbs.clone()).value(Prop::bind(move || shocks[1].get())).range(NumberRange::new(-300.0, 300.0, 5.0)).on_change(move |v: &Vec<f64>| shocks[1].set(v.clone()))
                )
                .child(
                    slider().label(copy::SC_FX()).format(copy::SC_PERCENT()).thumbs(thumbs).value(Prop::bind(move || shocks[2].get())).range(NumberRange::new(-20.0, 20.0, 0.5)).on_change(move |v: &Vec<f64>| shocks[2].set(v.clone()))
                )
                .child(
                    number_display().label(copy::SC_PNL()).value(Prop::bind(move || by_class().iter().sum::<f64>())).decimals(0u32).variant(NumberDisplayVariant::Delta).size(Size::Large)
                )
                .child(
                    bar_chart().label(copy::SC_BY_CLASS()).series(vec![SharedString::from(copy::SC_PNL())]).categories(props.classes).unit(copy::SC_UNIT()).variant(BarChartVariant::Grouped)
                        .values(Prop::bind(move || by_class().into_iter().map(|v| vec![v]).collect::<Vec<_>>()))
                )
        })
    })
}
