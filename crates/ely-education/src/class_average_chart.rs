//! 1035 ClassAverageChart: how classes compare over the term: each class's average across the assessments as lines, a legend that hides or shows a class, and the target average marked. (compose 06b0671c)

use ely_nsh_base::{ChartLegendEvent, ChartLegendVariant, LineChartVariant, StackVariant, chart_legend, line_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ClassAverageChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ClassAverageChartProps {
    /// The classes.
    #[prop(default)]
    pub classes: Prop<Vec<SharedString>>,
    /// The assessments in order.
    #[prop(default)]
    pub assessments: Prop<Vec<SharedString>>,
    /// Each class's averages.
    #[prop(default)]
    pub averages: Prop<Vec<Vec<f64>>>,
    /// The target average.
    #[prop(default)]
    pub target: Prop<f64>,
    /// Lines or areas.
    #[prop(default)]
    pub variant: Prop<ClassAverageChartVariant>,
}

/// The looks of [`ClassAverageChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ClassAverageChartVariant {
    /// Lines.
    #[default]
    Line,
    /// Areas.
    Area,
}

/// What a [`ClassAverageChart`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ClassAverageChartEvent {
    /// A class was hidden or shown.
    #[args(class_index, shown)]
    Toggle(u32, bool),
}

/// how classes compare over the term: each class's average across the assessments as lines, a legend that hides or shows a class, and the target average marked.
#[component]
pub fn ClassAverageChart(props: ClassAverageChartProps, cx: Scope<ClassAverageChartEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let hidden = signal(Vec::<u32>::new());
            let shown = move || (0..props.classes.with(|c| c.len()) as u32).filter(|i| !hidden.with(|h| h.contains(i))).collect::<Vec<_>>();
            stack().variant(StackVariant::Column)
                .child(
                    line_chart().label(copy::CA_LABEL()).ticks(props.assessments).unit(copy::CA_UNIT())
                        .series(Prop::bind(move || { let s = shown(); let mut n = props.classes.with(|c| s.iter().map(|i| c[*i as usize].clone()).collect::<Vec<_>>()); n.push(copy::CA_TARGET().into()); n }))
                        .values(Prop::bind(move || { let s = shown(); let n = props.assessments.with(|a| a.len()); let mut v = props.averages.with(|a| s.iter().filter_map(|i| a.get(*i as usize).cloned()).collect::<Vec<_>>()); v.push(vec![props.target.get(); n]); v }))
                        .variant(Prop::bind(move || match props.variant.get() { ClassAverageChartVariant::Line => LineChartVariant::Line, ClassAverageChartVariant::Area => LineChartVariant::Area }))
                )
                .child(
                    chart_legend().label(copy::CA_LEGEND()).items(props.classes).hidden(copy::CA_HIDDEN()).variant(ChartLegendVariant::Row)
                        .on_toggle(move |e: &ChartLegendEvent| { let ChartLegendEvent::Toggle(i, on) = e; hidden.update(|h| { h.retain(|x| x != i); if !*on { h.push(*i) } }); cx.emit(ClassAverageChartEvent::Toggle(*i, *on)) })
                )
        })
    })
}
