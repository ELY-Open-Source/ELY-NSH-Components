//! 1642 EtaPanel: the arrival: the clock time, the minutes left, and a ring of the trip done. (compose eaaaed5c)

use ely_nsh_base::{MonoReadoutVariant, ProgressRingVariant, Size, StackVariant, mono_readout, number_display, progress_ring, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EtaPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EtaPanelProps {
    /// The arrival time, as shown.
    #[prop(default)]
    pub arrival: Prop<SharedString>,
    /// The minutes left.
    #[prop(default)]
    pub minutes: Prop<f64>,
    /// The trip done, 0 to 100.
    #[prop(default)]
    pub done: Prop<f64>,
    /// A ticked or segmented ring.
    #[prop(default)]
    pub variant: Prop<EtaPanelVariant>,
}

/// The looks of [`EtaPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EtaPanelVariant {
    /// A ticked ring.
    #[default]
    Ticks,
    /// A segmented ring.
    Segments,
}

/// the arrival: the clock time, the minutes left, and a ring of the trip done.
#[component]
pub fn EtaPanel(props: EtaPanelProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Row)
                .child(
                    mono_readout().label(copy::EP_ARRIVE()).value(props.arrival).places(5).variant(MonoReadoutVariant::Frame)
                )
                .child(
                    number_display().label(copy::EP_LEFT()).value(props.minutes).unit(copy::EP_UNIT())
                )
                .child(
                    progress_ring().label(copy::EP_DONE()).value(props.done).format(copy::EP_PERCENT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { EtaPanelVariant::Ticks => ProgressRingVariant::Ticks, EtaPanelVariant::Segments => ProgressRingVariant::Segments }))
                )
        })
    })
}
