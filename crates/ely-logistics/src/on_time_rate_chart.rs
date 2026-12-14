//! 0798 OnTimeRateChart: on-time delivery per carrier week by week as traces, carriers hidden or shown from the legend, with this week's overall rate on a gauge. (compose ad5a89da)

use ely_nsh_base::{ChartLegendEvent, ChartLegendVariant, LineChartVariant, Size, StackVariant, chart_legend, gauge_chart, line_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OnTimeRateChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OnTimeRateChartProps {
    /// The weeks.
    #[prop(default)]
    pub weeks: Prop<Vec<SharedString>>,
    /// The carriers.
    #[prop(default)]
    pub carriers: Prop<Vec<SharedString>>,
    /// Each carrier's on-time percent per week.
    #[prop(default)]
    pub rates: Prop<Vec<Vec<f64>>>,
    /// This week's overall on-time percent.
    #[prop(default)]
    pub overall: Prop<f64>,
    /// Lines or areas.
    #[prop(default)]
    pub variant: Prop<OnTimeRateChartVariant>,
}

/// The looks of [`OnTimeRateChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OnTimeRateChartVariant {
    /// Lines.
    #[default]
    Line,
    /// Areas.
    Area,
}

/// on-time delivery per carrier week by week as traces, carriers hidden or shown from the legend, with this week's overall rate on a gauge.
#[component]
pub fn OnTimeRateChart(props: OnTimeRateChartProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let hidden = signal(Vec::<u32>::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shown = move || (0..props.carriers.with(|c| c.len()) as u32).filter(|i| hidden.with(|h| !h.contains(i))).collect::<Vec<_>>();
            stack().variant(StackVariant::Column)
                .child(
                    gauge_chart().label(copy::OT_OVERALL()).value(props.overall).max(100.0).unit(copy::OT_PERCENT()).marks(split(copy::OT_MARKS())).size(Size::Small)
                )
                .child(
                    chart_legend().label(copy::OT_LEGEND()).items(props.carriers).hidden(copy::OT_HIDDEN()).variant(ChartLegendVariant::Row)
                        .on_toggle(move |e: &ChartLegendEvent| { let ChartLegendEvent::Toggle(i, on) = e; hidden.update(|h| { h.retain(|x| x != i); if !*on { h.push(*i) } }) })
                )
                .child(
                    line_chart().label(copy::OT_CHART()).ticks(props.weeks).unit(copy::OT_PERCENT())
                        .series(Prop::bind(move || props.carriers.with(|c| shown().into_iter().map(|i| c[i as usize].clone()).collect::<Vec<_>>())))
                        .values(Prop::bind(move || props.rates.with(|r| shown().into_iter().map(|i| r.get(i as usize).cloned().unwrap_or_default()).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { OnTimeRateChartVariant::Line => LineChartVariant::Line, OnTimeRateChartVariant::Area => LineChartVariant::Area }))
                )
        })
    })
}
