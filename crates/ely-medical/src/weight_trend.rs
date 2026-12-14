//! 0917 WeightTrend: body weight over weeks: the latest weight and the change since the first week, the trend against the goal, and today's weight logged. (compose 3d84b62d)

use ely_nsh_base::{ButtonVariant, LineChartVariant, NumberDisplayVariant, NumberFieldVariant, NumberRange, Size, StackVariant, button, line_chart, number_display, number_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WeightTrend`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WeightTrendProps {
    /// The weeks.
    #[prop(default)]
    pub weeks: Prop<Vec<SharedString>>,
    /// Weight each week, kg.
    #[prop(default)]
    pub weights: Prop<Vec<f64>>,
    /// The goal weight, kg.
    #[prop(default)]
    pub goal: Prop<f64>,
    /// Lines or areas.
    #[prop(default)]
    pub variant: Prop<WeightTrendVariant>,
}

/// The looks of [`WeightTrend`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WeightTrendVariant {
    /// Lines.
    #[default]
    Line,
    /// Areas.
    Area,
}

/// What a [`WeightTrend`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WeightTrendEvent {
    /// A weight was logged.
    #[args(kilograms)]
    Log(f64),
}

/// body weight over weeks: the latest weight and the change since the first week, the trend against the goal, and today's weight logged.
#[component]
pub fn WeightTrend(props: WeightTrendProps, cx: Scope<WeightTrendEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let last = move || props.weights.with(|w| w.last().copied().unwrap_or(0.0));
            let today = signal(0.0f64);
            effect(move || today.set(last()));
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_display().label(copy::WG_NOW()).value(Prop::bind(last)).decimals(1).unit(copy::WG_KG()).size(Size::Large)
                        )
                        .child(
                            number_display().label(copy::WG_CHANGE()).value(Prop::bind(move || last() - props.weights.with(|w| w.first().copied().unwrap_or(0.0)))).decimals(1).unit(copy::WG_KG()).variant(NumberDisplayVariant::Delta)
                        )
                )
                .child(
                    line_chart().label(copy::WG_CHART()).series(split(copy::WG_SERIES())).ticks(props.weeks).unit(copy::WG_KG())
                        .values(Prop::bind(move || { let n = props.weights.with(|w| w.len()); vec![props.weights.get(), vec![props.goal.get(); n]] }))
                        .variant(Prop::bind(move || match props.variant.get() { WeightTrendVariant::Line => LineChartVariant::Line, WeightTrendVariant::Area => LineChartVariant::Area }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_field().label(copy::WG_TODAY()).value(Prop::bind(move || today.get())).range(NumberRange::new(20.0, 300.0, 0.1)).units(vec![SharedString::from(copy::WG_KG())]).variant(NumberFieldVariant::Unit).on_change(move |x: &f64| today.set(*x))
                        )
                        .child(
                            button().label(copy::WG_LOG()).variant(ButtonVariant::Primary).on_press(move || cx.emit(WeightTrendEvent::Log(today.get())))
                        )
                )
        })
    })
}
