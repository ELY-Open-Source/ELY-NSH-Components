//! 2496 CrowdDensity: crowd density at an event: the densest point on a dial, each area's density in bars, and a warning when an area passes the limit. (compose 13cd6e1b)

use ely_nsh_base::{AlertVariant, GaugeChartVariant, StackVariant, alert, bar_chart, gauge_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CrowdDensity`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CrowdDensityProps {
    /// The areas watched.
    #[prop(default)]
    pub areas: Prop<Vec<SharedString>>,
    /// People per square metre in each area.
    #[prop(default)]
    pub density: Prop<Vec<f64>>,
    /// The safe limit, people per square metre.
    #[prop(default)]
    pub limit: Prop<f64>,
    /// An arc or a meter.
    #[prop(default)]
    pub variant: Prop<CrowdDensityVariant>,
}

/// The looks of [`CrowdDensity`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CrowdDensityVariant {
    /// An arc.
    #[default]
    Arc,
    /// A meter.
    Meter,
}

/// What a [`CrowdDensity`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CrowdDensityEvent {
    /// The warning's action was pressed.
    Act,
}

/// crowd density at an event: the densest point on a dial, each area's density in bars, and a warning when an area passes the limit.
#[component]
pub fn CrowdDensity(props: CrowdDensityProps, cx: Scope<CrowdDensityEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let top = move || props.density.with(|d| d.iter().cloned().fold(0.0, f64::max));
            let over = move || props.density.with(|d| d.iter().filter(|x| **x > props.limit.get()).count());
            stack().variant(StackVariant::Column)
                .child(
                    alert().title(Prop::bind(move || SharedString::from(copy::CR_OVER().replace("{n}", &over().to_string())))).body(copy::CR_BODY()).action(copy::CR_ACT())
                        .variant(Prop::bind(move || if over() > 0 { AlertVariant::Danger } else { AlertVariant::Success }))
                        .on_action(move || cx.emit(CrowdDensityEvent::Act))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            gauge_chart().label(copy::CR_PEAK()).value(Prop::bind(top)).max(Prop::bind(move || props.limit.get() * 1.5)).unit(copy::CR_UNIT()).marks(split(copy::CR_ENDS()))
                                .variant(Prop::bind(move || match props.variant.get() { CrowdDensityVariant::Arc => GaugeChartVariant::Arc, CrowdDensityVariant::Meter => GaugeChartVariant::Meter }))
                        )
                        .child(
                            bar_chart().label(copy::CR_AREAS()).series(split(copy::CR_SERIES())).values(Prop::bind(move || { let n = props.density.with(|d| d.len()); vec![props.density.get(), vec![props.limit.get(); n]] })).categories(props.areas).unit(copy::CR_UNIT())
                        )
                )
        })
    })
}
