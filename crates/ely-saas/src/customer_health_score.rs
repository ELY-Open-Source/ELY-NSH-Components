//! 1153 CustomerHealthScore: how healthy one customer account is: a score on a gauge, the factors behind it each on a lamp bar, and the score's path over recent weeks. (compose 3f0af7ff)

use ely_nsh_base::{GaugeChartVariant, LedBarVariant, PanelVariant, Size, SparklineVariant, StackVariant, gauge_chart, led_bar, panel, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CustomerHealthScore`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CustomerHealthScoreProps {
    /// The account.
    #[prop(default)]
    pub account: Prop<SharedString>,
    /// The score, 0 to 100.
    #[prop(default)]
    pub score: Prop<f64>,
    /// What feeds the score.
    #[prop(default)]
    pub factors: Prop<Vec<SharedString>>,
    /// How well each factor does, 0 to 1.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// The score each week, oldest first.
    #[prop(default)]
    pub trend: Prop<Vec<f64>>,
    /// An arc or meter gauge.
    #[prop(default)]
    pub variant: Prop<CustomerHealthScoreVariant>,
}

/// The looks of [`CustomerHealthScore`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CustomerHealthScoreVariant {
    /// An arc.
    #[default]
    Arc,
    /// A meter.
    Meter,
}

/// how healthy one customer account is: a score on a gauge, the factors behind it each on a lamp bar, and the score's path over recent weeks.
#[component]
pub fn CustomerHealthScore(props: CustomerHealthScoreProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let bars = dynamic(move || stack().variant(StackVariant::Column).children(props.factors.get().into_iter().enumerate().map(|(i, f)| {
                led_bar().label(f).value(props.values.with(|v| v.get(i).copied().unwrap_or(0.0)) as f32).readout(copy::CH_READOUT()).segments(10).variant(LedBarVariant::Dot).size(Size::Small) })).into_element());
            panel().title(props.account).meta(Prop::bind(move || SharedString::from(ely_nsh_base::copy::parts(copy::CH_BANDS()).into_iter().nth(if props.score.get() < 40.0 { 0 } else if props.score.get() < 70.0 { 1 } else { 2 }).unwrap_or_default()))).variant(PanelVariant::Ruled)
                .child(
                    gauge_chart().label(copy::CH_SCORE()).value(props.score).max(100.0).unit(copy::CH_UNIT()).marks(split(copy::CH_MARKS()))
                        .variant(Prop::bind(move || match props.variant.get() { CustomerHealthScoreVariant::Arc => GaugeChartVariant::Arc, CustomerHealthScoreVariant::Meter => GaugeChartVariant::Meter }))
                )
                .child(
                    bars
                )
                .child(
                    sparkline().label(copy::CH_TREND()).values(props.trend).unit(copy::CH_UNIT()).variant(SparklineVariant::Line).size(Size::Small)
                )
        })
    })
}
