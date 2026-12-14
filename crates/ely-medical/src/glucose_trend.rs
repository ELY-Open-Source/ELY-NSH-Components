//! 0916 GlucoseTrend: blood glucose from a sensor: the latest reading on an LCD with a lamp lit while it is in range, the day's readings against the target band, and the share of time in range. (compose 3d84b62d)

use ely_nsh_base::{LedIndicatorVariant, LineChartVariant, PanelVariant, ProgressBarVariant, SegmentDisplayVariant, StackVariant, led_indicator, line_chart, panel, progress_bar, segment_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GlucoseTrend`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GlucoseTrendProps {
    /// The reading times.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Glucose, mmol/L.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// The bottom of the target band.
    #[prop(default)]
    pub low: Prop<f64>,
    /// The top of the target band.
    #[prop(default)]
    pub high: Prop<f64>,
    /// Lines or areas.
    #[prop(default)]
    pub variant: Prop<GlucoseTrendVariant>,
}

/// The looks of [`GlucoseTrend`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GlucoseTrendVariant {
    /// Lines.
    #[default]
    Line,
    /// Areas.
    Area,
}

/// blood glucose from a sensor: the latest reading on an LCD with a lamp lit while it is in range, the day's readings against the target band, and the share of time in range.
#[component]
pub fn GlucoseTrend(props: GlucoseTrendProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let last = move || props.values.with(|v| v.last().copied().unwrap_or(0.0));
            let inside = move |x: f64| x >= props.low.get() && x <= props.high.get();
            let tir = move || props.values.with(|v| if v.is_empty() { 0.0 } else { v.iter().filter(|x| inside(**x)).count() as f64 / v.len() as f64 * 100.0 });
            panel().title(copy::GL_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segment_display().label(copy::GL_LATEST()).value(Prop::bind(move || SharedString::from(format!("{:.1}", last())))).unit(copy::GL_UNIT()).places(4).variant(SegmentDisplayVariant::Lcd)
                        )
                        .child(
                            led_indicator().label(copy::GL_IN_RANGE()).lit(Prop::bind(move || inside(last()))).on(copy::GL_YES()).off(copy::GL_NO()).variant(LedIndicatorVariant::Signal)
                        )
                )
                .child(
                    line_chart().label(copy::GL_CHART()).series(split(copy::GL_SERIES())).ticks(props.times).unit(copy::GL_UNIT())
                        .values(Prop::bind(move || { let n = props.values.with(|v| v.len()); vec![props.values.get(), vec![props.low.get(); n], vec![props.high.get(); n]] }))
                        .variant(Prop::bind(move || match props.variant.get() { GlucoseTrendVariant::Line => LineChartVariant::Line, GlucoseTrendVariant::Area => LineChartVariant::Area }))
                )
                .child(
                    progress_bar().label(copy::GL_TIR()).value(Prop::bind(tir)).format(copy::GL_PERCENT()).variant(ProgressBarVariant::Cells)
                )
        })
    })
}
