//! 0878 TrendLabChart: lab results over time as lines, one per test, shown over three months, a year or all, with the unit on the axis. (compose 7c58d73b)

use ely_nsh_base::{LineChartVariant, Size, StackVariant, line_chart, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TrendLabChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TrendLabChartProps {
    /// The tests, one line each.
    #[prop(default)]
    pub tests: Prop<Vec<SharedString>>,
    /// The draw dates, oldest first.
    #[prop(default)]
    pub dates: Prop<Vec<SharedString>>,
    /// Each test's results, one per date.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// The unit.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// Lines or areas.
    #[prop(default)]
    pub variant: Prop<TrendLabChartVariant>,
}

/// The looks of [`TrendLabChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TrendLabChartVariant {
    /// Lines.
    #[default]
    Line,
    /// Areas.
    Area,
}

/// lab results over time as lines, one per test, shown over three months, a year or all, with the unit on the axis.
#[component]
pub fn TrendLabChart(props: TrendLabChartProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let span = signal(2u32);
            let from = move || { let n = props.dates.with(|d| d.len()); n.saturating_sub(match span.get() { 0 => 3, 1 => 12, _ => n }) };
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::TL_SPAN()).items(split(copy::TL_SPANS())).value(Prop::bind(move || span.get())).on_change(move |i: &u32| span.set(*i)).size(Size::Small)
                )
                .child(
                    line_chart().label(copy::TL_CHART()).series(props.tests).unit(props.unit)
                        .ticks(Prop::bind(move || props.dates.with(|d| d[from()..].to_vec())))
                        .values(Prop::bind(move || props.values.with(|v| v.iter().map(|row| row.get(from()..).map(|s| s.to_vec()).unwrap_or_default()).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { TrendLabChartVariant::Line => LineChartVariant::Line, TrendLabChartVariant::Area => LineChartVariant::Area }))
                )
        })
    })
}
