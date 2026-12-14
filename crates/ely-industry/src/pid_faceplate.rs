//! 2193 PidFaceplate: a PID loop's faceplate: process value, setpoint and output as readings, the process value as a bar, the setpoint to drag, the loop mode, and the tuning gains. (compose 0b56c0d9)

use ely_nsh_base::{HeadingVariant, NumberRange, ParameterReadoutVariant, Size, StackVariant, heading, kpi_strip, led_bar, parameter_readout, segmented_control, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PidFaceplate`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PidFaceplateProps {
    /// The loop tag.
    #[prop(default)]
    pub tag: Prop<SharedString>,
    /// Process value, 0 to 100 percent of span.
    #[prop(default)]
    pub pv: Prop<f64>,
    /// Setpoint, 0 to 100 percent of span.
    #[prop(default)]
    pub sp: Prop<f64>,
    /// Output, 0 to 100 percent.
    #[prop(default)]
    pub out: Prop<f64>,
    /// Proportional, integral and derivative.
    #[prop(default)]
    pub gains: Prop<Vec<f32>>,
    /// 0 manual, 1 auto, 2 cascade.
    #[prop(default)]
    pub mode: Prop<u32>,
    /// Ink or paper gains.
    #[prop(default)]
    pub variant: Prop<PidFaceplateVariant>,
}

/// The looks of [`PidFaceplate`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PidFaceplateVariant {
    /// Ink gains.
    #[default]
    Ink,
    /// Paper gains.
    Paper,
}

/// What a [`PidFaceplate`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PidFaceplateEvent {
    /// The setpoint was dragged.
    #[args(setpoint)]
    Setpoint(f64),
    /// The mode changed.
    #[args(mode)]
    Mode(u32),
}

/// a PID loop's faceplate: process value, setpoint and output as readings, the process value as a bar, the setpoint to drag, the loop mode, and the tuning gains.
#[component]
pub fn PidFaceplate(props: PidFaceplateProps, cx: Scope<PidFaceplateEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.tag).variant(HeadingVariant::Section)
                )
                .child(
                    kpi_strip().label(copy::PD_READINGS()).items(split(copy::PD_TERMS()))
                        .values(Prop::bind(move || vec![props.pv.get(), props.sp.get(), props.out.get()].into_iter().map(|v| SharedString::from(copy::PD_PERCENT().replace("{n}", &format!("{v:.1}")))).collect::<Vec<_>>()))
                )
                .child(
                    led_bar().label(copy::PD_PV()).value(Prop::bind(move || (props.pv.get() / 100.0).clamp(0.0, 1.0) as f32)).readout(copy::PD_READOUT()).segments(24u32)
                )
                .child(
                    slider().label(copy::PD_SP()).range(NumberRange::new(0.0, 100.0, 0.5)).format(copy::PD_THUMB()).value(Prop::bind(move || vec![props.sp.get()])).disabled(Prop::bind(move || props.mode.get() == 2))
                        .on_change(move |v: &Vec<f64>| if let Some(p) = v.first() { cx.emit(PidFaceplateEvent::Setpoint(*p)) })
                )
                .child(
                    segmented_control().label(copy::PD_MODE()).items(split(copy::PD_MODES())).value(props.mode).size(Size::Small).on_change(move |i: &u32| cx.emit(PidFaceplateEvent::Mode(*i)))
                )
                .child(
                    parameter_readout().label(copy::PD_TUNING()).names(split(copy::PD_GAINS())).values(props.gains).stored(props.gains).labels(split(copy::PD_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { PidFaceplateVariant::Ink => ParameterReadoutVariant::Ink, PidFaceplateVariant::Paper => ParameterReadoutVariant::Paper }))
                )
        })
    })
}
