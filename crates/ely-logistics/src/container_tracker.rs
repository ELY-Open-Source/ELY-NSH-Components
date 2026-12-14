//! 0712 ContainerTracker: a sea container: its number on a lit readout, the vessel, the ports of its voyage on a rail with the leg it is on, and the seal number. (compose ad5a89da)

use ely_nsh_base::{DotMatrixDisplayVariant, PanelVariant, TimelineVariant, dot_matrix_display, panel, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ContainerTracker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ContainerTrackerProps {
    /// The container number.
    #[prop(default)]
    pub number: Prop<SharedString>,
    /// The vessel carrying it.
    #[prop(default)]
    pub vessel: Prop<SharedString>,
    /// The ports of call, in order.
    #[prop(default)]
    pub ports: Prop<Vec<SharedString>>,
    /// When it reaches or reached each.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// The last port it reached.
    #[prop(default)]
    pub leg: Prop<u32>,
    /// The seal number.
    #[prop(default)]
    pub seal: Prop<SharedString>,
    /// LED or LCD readout.
    #[prop(default)]
    pub variant: Prop<ContainerTrackerVariant>,
}

/// The looks of [`ContainerTracker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ContainerTrackerVariant {
    /// An LED readout.
    #[default]
    Led,
    /// An LCD readout.
    Lcd,
}

/// What a [`ContainerTracker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ContainerTrackerEvent {
    /// A port was picked.
    #[args(port)]
    Select(u32),
}

/// a sea container: its number on a lit readout, the vessel, the ports of its voyage on a rail with the leg it is on, and the seal number.
#[component]
pub fn ContainerTracker(props: ContainerTrackerProps, cx: Scope<ContainerTrackerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            panel().title(props.vessel).meta(Prop::bind(move || SharedString::from(copy::CT_SEAL().replace("{seal}", &props.seal.get())))).variant(PanelVariant::Ink)
                .child(
                    dot_matrix_display().label(copy::CT_NUMBER()).messages(Prop::bind(move || vec![props.number.get()]))
                        .variant(Prop::bind(move || match props.variant.get() { ContainerTrackerVariant::Led => DotMatrixDisplayVariant::Ink, ContainerTrackerVariant::Lcd => DotMatrixDisplayVariant::Paper }))
                )
                .child(
                    timeline().label(copy::CT_VOYAGE()).events(props.ports).times(props.times).now(copy::CT_NOW()).current(props.leg).variant(TimelineVariant::Rail)
                        .on_select(move |i: &u32| cx.emit(ContainerTrackerEvent::Select(*i)))
                )
        })
    })
}
