//! 0946 InteractiveSimulation: a thrown ball to experiment with: sliders for launch angle and speed, the path it takes drawn as it changes, and its range, height and flight time read out. (compose 06b0671c)

use ely_nsh_base::{KpiStripVariant, LineChartVariant, NumberRange, SliderVariant, StackVariant, kpi_strip, line_chart, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InteractiveSimulation`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InteractiveSimulationProps {
    /// The launch angle in degrees, 5 to 85.
    #[prop(default)]
    pub angle: Prop<f64>,
    /// The launch speed in m/s, 5 to 40.
    #[prop(default)]
    pub speed: Prop<f64>,
    /// Line or area path.
    #[prop(default)]
    pub variant: Prop<InteractiveSimulationVariant>,
}

/// The looks of [`InteractiveSimulation`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InteractiveSimulationVariant {
    /// A line.
    #[default]
    Line,
    /// An area.
    Area,
}

/// What a [`InteractiveSimulation`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InteractiveSimulationEvent {
    /// The launch changed.
    #[args(angle, speed)]
    Change(f64, f64),
}

/// a thrown ball to experiment with: sliders for launch angle and speed, the path it takes drawn as it changes, and its range, height and flight time read out.
#[component]
pub fn InteractiveSimulation(props: InteractiveSimulationProps, cx: Scope<InteractiveSimulationEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let angle = signal(45.0f64);
            let speed = signal(20.0f64);
            effect(move || angle.set(props.angle.get()));
            effect(move || speed.set(props.speed.get()));
            let flight = move || { let (a, v) = (angle.get().to_radians(), speed.get()); 2.0 * v * a.sin() / 9.81 };
            let path = move || { let (a, v, t) = (angle.get().to_radians(), speed.get(), flight()); (0..=12).map(|k| { let s = t * k as f64 / 12.0; (v * a.sin() * s - 4.905 * s * s).max(0.0) }).collect::<Vec<_>>() };
            let ticks = move || { let (a, v, t) = (angle.get().to_radians(), speed.get(), flight()); (0..=12).map(|k| SharedString::from(format!("{:.0}", v * a.cos() * t * k as f64 / 12.0))).collect::<Vec<_>>() };
            let facts = move || { let (a, v, t) = (angle.get().to_radians(), speed.get(), flight()); vec![format!("{:.1} m", v * a.cos() * t).into(), format!("{:.1} m", (v * a.sin()).powi(2) / 19.62).into(), format!("{:.2} s", t).into()] };
            stack().variant(StackVariant::Column)
                .child(
                    slider().label(copy::IS_ANGLE()).value(Prop::bind(move || vec![angle.get()])).range(NumberRange::new(5.0, 85.0, 1.0)).format(copy::IS_DEGREES()).variant(SliderVariant::Bar)
                        .on_change(move |v: &Vec<f64>| { angle.set(v[0]); cx.emit(InteractiveSimulationEvent::Change(v[0], speed.get())) })
                )
                .child(
                    slider().label(copy::IS_SPEED()).value(Prop::bind(move || vec![speed.get()])).range(NumberRange::new(5.0, 40.0, 1.0)).format(copy::IS_MPS()).variant(SliderVariant::Bar)
                        .on_change(move |v: &Vec<f64>| { speed.set(v[0]); cx.emit(InteractiveSimulationEvent::Change(angle.get(), v[0])) })
                )
                .child(
                    line_chart().label(copy::IS_PATH()).series(split(copy::IS_SERIES())).values(Prop::bind(move || vec![path()])).ticks(Prop::bind(ticks)).unit(copy::IS_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { InteractiveSimulationVariant::Line => LineChartVariant::Line, InteractiveSimulationVariant::Area => LineChartVariant::Area }))
                )
                .child(
                    kpi_strip().label(copy::IS_RESULTS()).items(split(copy::IS_FACTS())).values(Prop::bind(facts)).variant(KpiStripVariant::Ink)
                )
        })
    })
}
