//! 0424 ValuationMetrics: valuation multiples against the sector median on a radar, each multiple and its percentile listed. (compose b5d59089)

use ely_nsh_base::{DescriptionListVariant, PanelVariant, RadarChartVariant, description_list, panel, radar_chart};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ValuationMetrics`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ValuationMetricsProps {
    /// P/E, forward P/E, P/B, P/S, EV/EBITDA and PEG, normalised 0 to 1.
    #[prop(default)]
    pub company: Prop<Vec<f64>>,
    /// The sector median, normalised alike.
    #[prop(default)]
    pub sector: Prop<Vec<f64>>,
    /// The multiples, as the caller writes them.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// Filled or outlined radar.
    #[prop(default)]
    pub variant: Prop<ValuationMetricsVariant>,
}

/// The looks of [`ValuationMetrics`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ValuationMetricsVariant {
    /// Filled areas.
    #[default]
    Filled,
    /// Outlines.
    Outline,
}

/// valuation multiples against the sector median on a radar, each multiple and its percentile listed.
#[component]
pub fn ValuationMetrics(props: ValuationMetricsProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::VM_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    radar_chart().label(copy::VM_TITLE()).axes(split(copy::VM_AXES())).series(split(copy::VM_SERIES()))
                        .values(Prop::bind(move || vec![props.company.get(), props.sector.get()]))
                        .variant(Prop::bind(move || match props.variant.get() { ValuationMetricsVariant::Filled => RadarChartVariant::Filled, ValuationMetricsVariant::Outline => RadarChartVariant::Outline }))
                )
                .child(
                    description_list().title(copy::VM_MULTIPLES()).terms(split(copy::VM_AXES())).details(props.figures).variant(DescriptionListVariant::Cells)
                )
        })
    })
}
