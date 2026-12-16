//! 2239 CapacityPlanner: load against capacity: hours booked per week stacked by line, the capacity line, the overtime to add on a slider, and the weeks still over. (compose 247baaca)

use ely_nsh_base::{BarChartVariant, CaptionVariant, NumberRange, StackVariant, bar_chart, caption, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CapacityPlanner`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CapacityPlannerProps {
    /// Each week.
    #[prop(default)]
    pub weeks: Prop<Vec<SharedString>>,
    /// Each line.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// Hours booked per line per week.
    #[prop(default)]
    pub loads: Prop<Vec<Vec<f64>>>,
    /// Hours available per week.
    #[prop(default)]
    pub capacity: Prop<f64>,
    /// Stacked or grouped bars.
    #[prop(default)]
    pub variant: Prop<CapacityPlannerVariant>,
}

/// The looks of [`CapacityPlanner`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CapacityPlannerVariant {
    /// Stacked bars.
    #[default]
    Stacked,
    /// Grouped bars.
    Grouped,
}

/// What a [`CapacityPlanner`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CapacityPlannerEvent {
    /// Overtime was set.
    #[args(hours)]
    Overtime(f64),
}

/// load against capacity: hours booked per week stacked by line, the capacity line, the overtime to add on a slider, and the weeks still over.
#[component]
pub fn CapacityPlanner(props: CapacityPlannerProps, cx: Scope<CapacityPlannerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let extra = signal(0.0f64);
            let over = move || { let cap = props.capacity.get() + extra.get(); props.weeks.with(|w| (0..w.len()).filter(|i| props.loads.with(|l| l.iter().map(|r| r.get(*i).copied().unwrap_or(0.0)).sum::<f64>()) > cap).count()) };
            stack().variant(StackVariant::Column)
                .child(
                    bar_chart().label(copy::CP_TITLE()).series(props.lines).values(props.loads).categories(props.weeks).unit(copy::CP_HOURS())
                        .variant(Prop::bind(move || match props.variant.get() { CapacityPlannerVariant::Stacked => BarChartVariant::Stacked, CapacityPlannerVariant::Grouped => BarChartVariant::Grouped }))
                )
                .child(
                    slider().label(copy::CP_OVERTIME()).range(NumberRange::new(0.0, 80.0, 4.0)).format(copy::CP_THUMB()).value(Prop::bind(move || vec![extra.get()]))
                        .on_change(move |v: &Vec<f64>| if let Some(h) = v.first() { extra.set(*h); cx.emit(CapacityPlannerEvent::Overtime(*h)) })
                )
                .child(
                    caption().variant(CaptionVariant::Note).text(Prop::bind(move || SharedString::from(copy::CP_OVER().replace("{n}", &over().to_string()).replace("{cap}", &format!("{:.0}", props.capacity.get() + extra.get())))))
                )
        })
    })
}
