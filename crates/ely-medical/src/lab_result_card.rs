//! 0822 LabResultCard: one lab result: the value and unit large, flagged low, in range or high against the reference range shown beside it, and the last results as a trend. (compose 3d84b62d)

use ely_nsh_base::{BadgeVariant, PanelVariant, Size, SparklineVariant, StackVariant, badge, number_display, panel, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LabResultCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LabResultCardProps {
    /// The test name.
    #[prop(default)]
    pub test: Prop<SharedString>,
    /// The result.
    #[prop(default)]
    pub value: Prop<f64>,
    /// Its unit.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// The bottom of the reference range.
    #[prop(default)]
    pub low: Prop<f64>,
    /// The top of the reference range.
    #[prop(default)]
    pub high: Prop<f64>,
    /// Earlier results, oldest first.
    #[prop(default)]
    pub trend: Prop<Vec<f64>>,
    /// Line or bar trend.
    #[prop(default)]
    pub variant: Prop<LabResultCardVariant>,
}

/// The looks of [`LabResultCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LabResultCardVariant {
    /// A line trend.
    #[default]
    Line,
    /// A bar trend.
    Bars,
}

/// one lab result: the value and unit large, flagged low, in range or high against the reference range shown beside it, and the last results as a trend.
#[component]
pub fn LabResultCard(props: LabResultCardProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let flag = move || { let v = props.value.get(); if v < props.low.get() { 0 } else if v > props.high.get() { 2 } else { 1 } };
            let range = move || SharedString::from(copy::LR_RANGE().replace("{low}", &props.low.get().to_string()).replace("{high}", &props.high.get().to_string()));
            panel().title(props.test).meta(Prop::bind(range)).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_display().label(copy::LR_RESULT()).value(props.value).decimals(1).unit(props.unit).size(Size::Large)
                        )
                        .child(
                            badge().label(Prop::bind(move || split(copy::LR_FLAGS())[flag()].clone())).variant(Prop::bind(move || if flag() == 1 { BadgeVariant::Outline } else { BadgeVariant::Accent }))
                        )
                )
                .child(
                    sparkline().label(copy::LR_TREND()).values(props.trend).unit(props.unit)
                        .variant(Prop::bind(move || match props.variant.get() { LabResultCardVariant::Line => SparklineVariant::Line, LabResultCardVariant::Bars => SparklineVariant::Bars }))
                )
        })
    })
}
