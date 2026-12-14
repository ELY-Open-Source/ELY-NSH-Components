//! 2212 ConditionMonitoring: condition across the fleet: each asset by each measure as a health grid, worst in the strongest tone, with a legend, a cell to open, and the asset that needs care first. (compose 0b56c0d9)

use ely_nsh_base::{CalloutVariant, HeadingVariant, HeatmapVariant, StackVariant, callout, heading, heatmap, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ConditionMonitoring`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ConditionMonitoringProps {
    /// Each asset.
    #[prop(default)]
    pub assets: Prop<Vec<SharedString>>,
    /// Each measure.
    #[prop(default)]
    pub measures: Prop<Vec<SharedString>>,
    /// Each asset's health per measure, 0 good to 1 bad.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// Cells or dots.
    #[prop(default)]
    pub variant: Prop<ConditionMonitoringVariant>,
}

/// The looks of [`ConditionMonitoring`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ConditionMonitoringVariant {
    /// Cells.
    #[default]
    Cells,
    /// Dots.
    Dots,
}

/// What a [`ConditionMonitoring`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ConditionMonitoringEvent {
    /// An asset was opened.
    #[args(asset)]
    Open(u32),
}

/// condition across the fleet: each asset by each measure as a health grid, worst in the strongest tone, with a legend, a cell to open, and the asset that needs care first.
#[component]
pub fn ConditionMonitoring(props: ConditionMonitoringProps, cx: Scope<ConditionMonitoringEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let worst = move || props.values.with(|v| v.iter().enumerate().map(|(i, r)| (i, r.iter().cloned().fold(0.0, f64::max))).max_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, _)| i));
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::CM_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    heatmap().label(copy::CM_TITLE()).rows(props.assets).columns(props.measures).values(props.values).legend(split(copy::CM_LEGEND()))
                        .variant(Prop::bind(move || match props.variant.get() { ConditionMonitoringVariant::Cells => HeatmapVariant::Cells, ConditionMonitoringVariant::Dots => HeatmapVariant::Dots }))
                        .on_select(move |i: &u32| cx.emit(ConditionMonitoringEvent::Open(*i)))
                )
                .child(
                    callout().title(copy::CM_FIRST()).body(Prop::bind(move || worst().and_then(|i| props.assets.with(|a| a.get(i).cloned())).unwrap_or_default())).variant(CalloutVariant::Warning)
                )
        })
    })
}
