//! 2319 InverterStatus: one inverter: its state lamp, AC output, DC and AC readings, and a power key to run or stop it. (compose df1b3680)

use ely_nsh_base::{DescriptionListVariant, NumberDisplayVariant, PanelVariant, StackVariant, StatusDotVariant, description_list, number_display, panel, power_toggle, stack, status_dot};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InverterStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InverterStatusProps {
    /// The inverter.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Its state: 0 producing, 1 standby, 2 derated, 3 fault.
    #[prop(default)]
    pub state: Prop<u32>,
    /// AC output, in kW.
    #[prop(default)]
    pub power: Prop<f64>,
    /// DC voltage, DC current, AC voltage and temperature.
    #[prop(default)]
    pub readings: Prop<Vec<SharedString>>,
    /// Running.
    #[prop(default)]
    pub running: Prop<bool>,
    /// A plain or delta readout.
    #[prop(default)]
    pub variant: Prop<InverterStatusVariant>,
}

/// The looks of [`InverterStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InverterStatusVariant {
    /// A plain readout.
    #[default]
    Plain,
    /// A delta readout.
    Delta,
}

/// What a [`InverterStatus`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InverterStatusEvent {
    /// Run was switched.
    #[args(run)]
    Run(bool),
}

/// one inverter: its state lamp, AC output, DC and AC readings, and a power key to run or stop it.
#[component]
pub fn InverterStatus(props: InverterStatusProps, cx: Scope<InverterStatusEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let word = move || split(copy::IN_STATES()).get(props.state.get() as usize).cloned().unwrap_or_default();
            let dot = move || match props.state.get() { 0 => StatusDotVariant::Online, 1 => StatusDotVariant::Idle, 2 => StatusDotVariant::Busy, _ => StatusDotVariant::Offline };
            panel().title(props.name).meta(copy::IN_META()).variant(PanelVariant::Inset)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            status_dot().label(Prop::bind(word)).variant(Prop::bind(dot))
                        )
                        .child(
                            number_display().value(props.power).decimals(1).label(copy::IN_OUTPUT()).unit(copy::IN_KW())
                                .variant(Prop::bind(move || match props.variant.get() { InverterStatusVariant::Plain => NumberDisplayVariant::Plain, InverterStatusVariant::Delta => NumberDisplayVariant::Delta }))
                        )
                )
                .child(
                    description_list().title(copy::IN_READINGS()).terms(split(copy::IN_TERMS())).details(props.readings).variant(DescriptionListVariant::Cells)
                )
                .child(
                    power_toggle().label(copy::IN_RUN()).on(copy::IN_ON()).off(copy::IN_OFF()).checked(props.running).on_change(move |b: &bool| cx.emit(InverterStatusEvent::Run(*b)))
                )
        })
    })
}
