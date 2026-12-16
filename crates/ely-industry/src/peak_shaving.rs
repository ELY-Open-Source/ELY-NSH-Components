//! 2288 PeakShaving: peak shaving: site demand over the day against the target, a slider for the target, a lamp while the battery shaves, and the battery's charge. (compose 247baaca)

use ely_nsh_base::{LedIndicatorVariant, LineChartVariant, NumberRange, Size, StackVariant, led_indicator, line_chart, mono_readout, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PeakShaving`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PeakShavingProps {
    /// Each slot.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// Site demand in kW each slot.
    #[prop(default)]
    pub demand: Prop<Vec<f64>>,
    /// The demand target in kW.
    #[prop(default)]
    pub target: Prop<f64>,
    /// The battery's charge.
    #[prop(default)]
    pub charge: Prop<SharedString>,
    /// Line or area.
    #[prop(default)]
    pub variant: Prop<PeakShavingVariant>,
}

/// The looks of [`PeakShaving`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PeakShavingVariant {
    /// Lines.
    #[default]
    Line,
    /// Areas.
    Area,
}

/// What a [`PeakShaving`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PeakShavingEvent {
    /// The target was moved.
    #[args(kw)]
    Target(f64),
}

/// peak shaving: site demand over the day against the target, a slider for the target, a lamp while the battery shaves, and the battery's charge.
#[component]
pub fn PeakShaving(props: PeakShavingProps, cx: Scope<PeakShavingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            led_indicator().label(copy::PK_SHAVING()).lit(Prop::bind(move || props.demand.with(|d| d.last().copied().unwrap_or(0.0)) > props.target.get())).on(copy::PK_ON()).off(copy::PK_OFF()).variant(LedIndicatorVariant::Signal)
                        )
                        .child(
                            mono_readout().label(copy::PK_BATTERY()).value(props.charge).unit(copy::PK_PERCENT()).places(3u32).size(Size::Small)
                        )
                )
                .child(
                    line_chart().label(copy::PK_TITLE()).series(split(copy::PK_SERIES())).ticks(props.ticks).unit(copy::PK_KW())
                        .values(Prop::bind(move || vec![props.demand.get(), vec![props.target.get(); props.demand.with(|d| d.len())]]))
                        .variant(Prop::bind(move || match props.variant.get() { PeakShavingVariant::Line => LineChartVariant::Line, PeakShavingVariant::Area => LineChartVariant::Area }))
                )
                .child(
                    slider().label(copy::PK_TARGET()).value(Prop::bind(move || vec![props.target.get()])).range(NumberRange::new(0.0, 2000.0, 50.0)).format(copy::PK_FORMAT())
                        .on_change(move |v: &Vec<f64>| cx.emit(PeakShavingEvent::Target(v.first().copied().unwrap_or(0.0))))
                )
        })
    })
}
