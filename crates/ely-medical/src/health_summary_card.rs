//! 0818 HealthSummaryCard: a patient's latest vitals at a glance: each reading on a strip, the weight trend under it, and when it was last updated. (compose 7c58d73b)

use ely_nsh_base::{KpiStripVariant, PanelVariant, SparklineVariant, kpi_strip, panel, sparkline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HealthSummaryCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HealthSummaryCardProps {
    /// The reading names.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// The readings with units.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// Weight over recent weeks.
    #[prop(default)]
    pub trend: Prop<Vec<f64>>,
    /// When it was last updated.
    #[prop(default)]
    pub updated: Prop<SharedString>,
    /// Strip or ink readings.
    #[prop(default)]
    pub variant: Prop<HealthSummaryCardVariant>,
}

/// The looks of [`HealthSummaryCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HealthSummaryCardVariant {
    /// A strip.
    #[default]
    Strip,
    /// Ink readings.
    Ink,
}

/// a patient's latest vitals at a glance: each reading on a strip, the weight trend under it, and when it was last updated.
#[component]
pub fn HealthSummaryCard(props: HealthSummaryCardProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            panel().title(copy::HS_TITLE()).meta(props.updated).variant(PanelVariant::Ruled)
                .child(
                    kpi_strip().label(copy::HS_VITALS()).items(props.names).values(props.values)
                        .variant(Prop::bind(move || match props.variant.get() { HealthSummaryCardVariant::Strip => KpiStripVariant::Strip, HealthSummaryCardVariant::Ink => KpiStripVariant::Ink }))
                )
                .child(
                    sparkline().label(copy::HS_TREND()).values(props.trend).unit(copy::HS_KG()).variant(SparklineVariant::Line)
                )
        })
    })
}
