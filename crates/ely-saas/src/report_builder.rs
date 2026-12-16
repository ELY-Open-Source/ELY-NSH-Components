//! 1077 ReportBuilder: building a report: the field to group by, the figures to show as chips, the rules rows must meet, and a bar preview beside them. (compose ffc44666)

use ely_nsh_base::{BarChartVariant, ButtonVariant, SelectItem, Size, StackVariant, bar_chart, button, chip_select, query_builder, select, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReportBuilder`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReportBuilderProps {
    /// The fields to group and filter by.
    #[prop(default)]
    pub fields: Prop<Vec<SharedString>>,
    /// The figures that can be shown.
    #[prop(default)]
    pub metrics: Prop<Vec<SharedString>>,
    /// The preview's groups.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// The preview: each figure's value per group.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// Grouped or stacked bars.
    #[prop(default)]
    pub variant: Prop<ReportBuilderVariant>,
}

/// The looks of [`ReportBuilder`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReportBuilderVariant {
    /// Grouped bars.
    #[default]
    Grouped,
    /// Stacked bars.
    Stacked,
}

/// What a [`ReportBuilder`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReportBuilderEvent {
    /// The report was saved.
    #[args(group, figures, rules)]
    Save(u32, Vec<String>, String),
}

/// building a report: the field to group by, the figures to show as chips, the rules rows must meet, and a bar preview beside them.
#[component]
pub fn ReportBuilder(props: ReportBuilderProps, cx: Scope<ReportBuilderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let group = signal(None::<SharedString>);
            let picked = signal(Vec::<String>::new());
            let rules = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shown = move || props.metrics.with(|m| m.iter().enumerate().filter(|(_, x)| picked.get().iter().any(|p| p.as_str() == x.as_ref())).map(|(i, _)| i).collect::<Vec<_>>());
            stack().variant(StackVariant::Row)
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            select().label(copy::RB_GROUP()).items(Prop::bind(move || props.fields.get().into_iter().enumerate().map(|(i, f)| SelectItem::new(i.to_string(), f)).collect::<Vec<_>>())).value(Prop::bind(move || group.get())).placeholder(copy::RB_PICK()).size(Size::Small)
                                .on_change(move |v: &String| group.set(Some(v.clone().into())))
                        )
                        .child(
                            chip_select().label(copy::RB_METRICS()).items(props.metrics).value(Prop::bind(move || picked.get().into_iter().map(SharedString::from).collect::<Vec<_>>())).size(Size::Small).on_change(move |v: &Vec<String>| picked.set(v.clone()))
                        )
                        .child(
                            query_builder().title(copy::RB_RULES()).fields(props.fields).operators(split(copy::RB_OPERATORS())).placeholder(copy::RB_VALUE()).combinators(split(copy::RB_JOINS())).add(copy::RB_ADD()).remove(copy::RB_REMOVE()).preview(copy::RB_QUERY())
                                .on_change(move |v: &String| rules.set(v.clone()))
                        )
                        .child(
                            button().label(copy::RB_SAVE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(ReportBuilderEvent::Save(group.get().and_then(|g| g.parse().ok()).unwrap_or(0), picked.get(), rules.get())))
                        )
                )
                .child(
                    bar_chart().label(copy::RB_PREVIEW()).categories(props.ticks)
                        .series(Prop::bind(move || props.metrics.with(|m| shown().into_iter().filter_map(|i| m.get(i).cloned()).collect::<Vec<_>>())))
                        .values(Prop::bind(move || props.values.with(|v| shown().into_iter().filter_map(|i| v.get(i).cloned()).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { ReportBuilderVariant::Grouped => BarChartVariant::Grouped, ReportBuilderVariant::Stacked => BarChartVariant::Stacked }))
                )
        })
    })
}
