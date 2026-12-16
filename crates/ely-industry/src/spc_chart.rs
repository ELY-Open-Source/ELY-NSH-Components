//! 2242 SpcChart: a control chart: subgroup means over time with the upper, centre and lower control lines, and a lamp when a point falls outside them. (compose 247baaca)

use ely_nsh_base::{CaptionVariant, LedIndicatorVariant, LineChartVariant, StackVariant, caption, led_indicator, line_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SpcChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SpcChartProps {
    /// Each subgroup's mean.
    #[prop(default)]
    pub means: Prop<Vec<f64>>,
    /// Each subgroup's time.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// Upper control limit, centre line, lower control limit.
    #[prop(default)]
    pub limits: Prop<Vec<f64>>,
    /// The unit.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// Lines or areas.
    #[prop(default)]
    pub variant: Prop<SpcChartVariant>,
}

/// The looks of [`SpcChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SpcChartVariant {
    /// Lines.
    #[default]
    Line,
    /// Areas.
    Area,
}

/// a control chart: subgroup means over time with the upper, centre and lower control lines, and a lamp when a point falls outside them.
#[component]
pub fn SpcChart(props: SpcChartProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let lim = move |i: usize| props.limits.with(|l| l.get(i).copied().unwrap_or(0.0));
            let out = move || props.means.with(|m| m.iter().filter(|v| **v > lim(0) || **v < lim(2)).count());
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            led_indicator().label(copy::SX_CONTROL()).lit(Prop::bind(move || out() > 0)).on(copy::SX_OUT()).off(copy::SX_IN()).variant(LedIndicatorVariant::Accent)
                        )
                        .child(
                            caption().variant(CaptionVariant::Note).text(Prop::bind(move || SharedString::from(copy::SX_POINTS().replace("{n}", &out().to_string()))))
                        )
                )
                .child(
                    line_chart().label(copy::SX_TITLE()).series(split(copy::SX_SERIES())).ticks(props.ticks).unit(props.unit)
                        .values(Prop::bind(move || { let n = props.means.with(|m| m.len()); vec![props.means.get(), vec![lim(0); n], vec![lim(1); n], vec![lim(2); n]] }))
                        .variant(Prop::bind(move || match props.variant.get() { SpcChartVariant::Line => LineChartVariant::Line, SpcChartVariant::Area => LineChartVariant::Area }))
                )
        })
    })
}
