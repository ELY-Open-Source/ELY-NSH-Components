//! 0555 CreditScoreGauge: a credit score on a gauge from 300 to 850, its band stamped under it and the score's recent months traced. (compose e926d1c2)

use ely_nsh_base::{BadgeVariant, GaugeChartVariant, MonoReadoutVariant, Size, SparklineVariant, StackVariant, badge, gauge_chart, mono_readout, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CreditScoreGauge`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CreditScoreGaugeProps {
    /// The score, 300 to 850.
    #[prop(default)]
    pub score: Prop<f64>,
    /// The score over recent months, oldest first.
    #[prop(default)]
    pub history: Prop<Vec<f64>>,
    /// Arc or meter gauge.
    #[prop(default)]
    pub variant: Prop<CreditScoreGaugeVariant>,
    /// The gauge's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`CreditScoreGauge`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CreditScoreGaugeVariant {
    /// An arc gauge.
    #[default]
    Arc,
    /// A meter gauge.
    Meter,
}

/// a credit score on a gauge from 300 to 850, its band stamped under it and the score's recent months traced.
#[component]
pub fn CreditScoreGauge(props: CreditScoreGaugeProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let band = move || { let s = props.score.get(); let i = [580.0, 670.0, 740.0, 800.0].iter().filter(|b| s >= **b).count(); SharedString::from(ely_nsh_base::copy::parts(copy::SCO_BANDS()).into_iter().nth(i).unwrap_or_default()) };
            stack().variant(StackVariant::Center)
                .child(
                    gauge_chart().label(copy::SCO_TITLE()).value(Prop::bind(move || props.score.get() - 300.0)).max(550.0).unit(copy::SCO_UNIT()).marks(split(copy::SCO_ENDS())).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { CreditScoreGaugeVariant::Arc => GaugeChartVariant::Arc, CreditScoreGaugeVariant::Meter => GaugeChartVariant::Meter }))
                )
                .child(
                    mono_readout().label(copy::SCO_SCORE()).value(Prop::bind(move || SharedString::from(format!("{:.0}", props.score.get())))).places(3).variant(MonoReadoutVariant::Lcd)
                )
                .child(
                    badge().label(Prop::bind(band)).variant(BadgeVariant::Ink)
                )
                .child(
                    sparkline().label(copy::SCO_HISTORY()).values(props.history).variant(SparklineVariant::Bars)
                )
        })
    })
}
