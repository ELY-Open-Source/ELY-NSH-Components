//! 1515 WasherStatus: the washing machine: the program, where the cycle is, the time left, and a key to pause. (compose 7fde77d6)

use ely_nsh_base::{ButtonVariant, HeadingVariant, MonoReadoutVariant, Size, StackVariant, StepIndicatorVariant, button, heading, mono_readout, stack, step_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WasherStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WasherStatusProps {
    /// The program.
    #[prop(default)]
    pub program: Prop<SharedString>,
    /// The stage: 0 wash, 1 rinse, 2 spin, 3 done.
    #[prop(default)]
    pub stage: Prop<u32>,
    /// The time left, as shown.
    #[prop(default)]
    pub left: Prop<SharedString>,
    /// Stops or numbered stages.
    #[prop(default)]
    pub variant: Prop<WasherStatusVariant>,
}

/// The looks of [`WasherStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WasherStatusVariant {
    /// Stops.
    #[default]
    Stops,
    /// Numbered stages.
    Numbered,
}

/// What a [`WasherStatus`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WasherStatusEvent {
    /// Pause was pressed.
    Pause,
}

/// the washing machine: the program, where the cycle is, the time left, and a key to pause.
#[component]
pub fn WasherStatus(props: WasherStatusProps, cx: Scope<WasherStatusEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.program).variant(HeadingVariant::Section)
                )
                .child(
                    step_indicator().items(split(copy::WS_STAGES())).value(props.stage).step_label(copy::WS_STEP()).complete(copy::WS_COMPLETE()).current(copy::WS_CURRENT()).upcoming(copy::WS_UPCOMING())
                        .variant(Prop::bind(move || match props.variant.get() { WasherStatusVariant::Stops => StepIndicatorVariant::Stops, WasherStatusVariant::Numbered => StepIndicatorVariant::Numbered }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            mono_readout().label(copy::WS_LEFT()).value(props.left).places(5).variant(MonoReadoutVariant::Lcd)
                        )
                        .child(
                            button().label(copy::WS_PAUSE()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(WasherStatusEvent::Pause))
                        )
                )
        })
    })
}
