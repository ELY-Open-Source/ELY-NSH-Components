//! 2249 GaugeRnR: a gauge study: the share of variation from the gauge on a readout with its verdict, where the variation comes from as a ring, and the distinct categories it can tell apart. (compose 0b56c0d9)

use ely_nsh_base::{HeadingVariant, NumberDisplayVariant, PieChartVariant, Size, StackVariant, TagVariant, heading, mono_readout, number_display, pie_chart, stack, tag};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GaugeRnR`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GaugeRnRProps {
    /// The gauge studied.
    #[prop(default)]
    pub gauge: Prop<SharedString>,
    /// Gauge variation, percent of total.
    #[prop(default)]
    pub grr: Prop<f64>,
    /// Repeatability, reproducibility and part variation.
    #[prop(default)]
    pub sources: Prop<Vec<f64>>,
    /// Distinct categories.
    #[prop(default)]
    pub categories: Prop<u32>,
    /// A pie or a donut.
    #[prop(default)]
    pub variant: Prop<GaugeRnRVariant>,
}

/// The looks of [`GaugeRnR`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GaugeRnRVariant {
    /// A pie.
    #[default]
    Pie,
    /// A donut.
    Donut,
}

/// a gauge study: the share of variation from the gauge on a readout with its verdict, where the variation comes from as a ring, and the distinct categories it can tell apart.
#[component]
pub fn GaugeRnR(props: GaugeRnRProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let verdict = move || { let g = props.grr.get(); SharedString::from(if g < 10.0 { copy::GR_GOOD() } else if g <= 30.0 { copy::GR_MAYBE() } else { copy::GR_BAD() }) };
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.gauge).variant(HeadingVariant::Section)
                        )
                        .child(
                            tag().label(Prop::bind(verdict)).size(Size::Small).variant(Prop::bind(move || if props.grr.get() < 10.0 { TagVariant::Outline } else { TagVariant::Ink }))
                        )
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_display().label(copy::GR_GRR()).value(props.grr).decimals(1u32).unit(copy::GR_PERCENT()).variant(NumberDisplayVariant::Plain)
                        )
                        .child(
                            mono_readout().label(copy::GR_NDC()).value(Prop::bind(move || SharedString::from(props.categories.get().to_string()))).places(2u32).size(Size::Small)
                        )
                )
                .child(
                    pie_chart().label(copy::GR_SOURCES()).slices(split(copy::GR_SOURCE_NAMES())).values(props.sources).unit(copy::GR_PERCENT()).total(copy::GR_TOTAL())
                        .variant(Prop::bind(move || match props.variant.get() { GaugeRnRVariant::Pie => PieChartVariant::Pie, GaugeRnRVariant::Donut => PieChartVariant::Donut }))
                )
        })
    })
}
