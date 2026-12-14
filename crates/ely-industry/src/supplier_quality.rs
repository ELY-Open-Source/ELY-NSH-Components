//! 2253 SupplierQuality: suppliers compared: each supplier's quality, delivery, cost and response on a radar, and the defect rate for each in parts per million. (compose 0b56c0d9)

use ely_nsh_base::{RadarChartVariant, StackVariant, kpi_strip, radar_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SupplierQuality`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SupplierQualityProps {
    /// Each supplier.
    #[prop(default)]
    pub suppliers: Prop<Vec<SharedString>>,
    /// Each supplier's score on each axis, 0 to 100.
    #[prop(default)]
    pub scores: Prop<Vec<Vec<f64>>>,
    /// Each supplier's defect rate.
    #[prop(default)]
    pub ppm: Prop<Vec<SharedString>>,
    /// Filled or outline.
    #[prop(default)]
    pub variant: Prop<SupplierQualityVariant>,
}

/// The looks of [`SupplierQuality`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SupplierQualityVariant {
    /// Filled.
    #[default]
    Filled,
    /// Outline.
    Outline,
}

/// suppliers compared: each supplier's quality, delivery, cost and response on a radar, and the defect rate for each in parts per million.
#[component]
pub fn SupplierQuality(props: SupplierQualityProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    radar_chart().label(copy::SQ_TITLE()).axes(split(copy::SQ_AXES())).series(props.suppliers).values(props.scores)
                        .variant(Prop::bind(move || match props.variant.get() { SupplierQualityVariant::Filled => RadarChartVariant::Filled, SupplierQualityVariant::Outline => RadarChartVariant::Outline }))
                )
                .child(
                    kpi_strip().label(copy::SQ_PPM()).items(props.suppliers).values(props.ppm)
                )
        })
    })
}
