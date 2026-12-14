//! 2403 CompressorStation: a compressor station: suction and discharge pressure and throughput, and a lever for each unit to run, hold or stop it. (compose df1b3680)

use ely_nsh_base::{KpiStripVariant, StackVariant, ToggleLeverEvent, ToggleLeverVariant, kpi_strip, stack, toggle_lever};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CompressorStation`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CompressorStationProps {
    /// Suction pressure, discharge pressure and throughput.
    #[prop(default)]
    pub readings: Prop<Vec<SharedString>>,
    /// The compressor units.
    #[prop(default)]
    pub units: Prop<Vec<SharedString>>,
    /// Each unit's lever: 0 run, 1 standby, 2 stop.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// Bats or rockers.
    #[prop(default)]
    pub variant: Prop<CompressorStationVariant>,
}

/// The looks of [`CompressorStation`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CompressorStationVariant {
    /// Bats.
    #[default]
    Bat,
    /// Rockers.
    Rocker,
}

/// What a [`CompressorStation`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CompressorStationEvent {
    /// A unit's lever moved.
    #[args(unit, state)]
    Unit(u32, u32),
}

/// a compressor station: suction and discharge pressure and throughput, and a lever for each unit to run, hold or stop it.
#[component]
pub fn CompressorStation(props: CompressorStationProps, cx: Scope<CompressorStationEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::CO_READINGS()).items(split(copy::CO_ITEMS())).values(props.readings).variant(KpiStripVariant::Strip)
                )
                .child(
                    toggle_lever().labels(props.units).positions(Prop::bind(move || vec![split(copy::CO_STATES()); props.units.with(|u| u.len())])).values(props.states)
                        .variant(Prop::bind(move || match props.variant.get() { CompressorStationVariant::Bat => ToggleLeverVariant::Bat, CompressorStationVariant::Rocker => ToggleLeverVariant::Rocker }))
                        .on_change(move |e: &ToggleLeverEvent| { let ToggleLeverEvent::Change(u, s) = e; cx.emit(CompressorStationEvent::Unit(*u, *s)) })
                )
        })
    })
}
