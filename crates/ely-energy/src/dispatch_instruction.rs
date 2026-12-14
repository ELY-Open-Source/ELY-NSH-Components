//! 2309 DispatchInstruction: an instruction from dispatch to a plant: the target output, the time it takes effect, a note, and keys to acknowledge or reject it. (compose df1b3680)

use ely_nsh_base::{ButtonVariant, CardVariant, CountdownVariant, MonoReadoutVariant, Size, StackVariant, button, card, countdown, mono_readout, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DispatchInstruction`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DispatchInstructionProps {
    /// The plant or unit.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// The target output.
    #[prop(default)]
    pub target: Prop<SharedString>,
    /// When it takes effect, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub at: Prop<f64>,
    /// The dispatcher's note.
    #[prop(default)]
    pub note: Prop<SharedString>,
    /// An outline or a rail.
    #[prop(default)]
    pub variant: Prop<DispatchInstructionVariant>,
}

/// The looks of [`DispatchInstruction`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DispatchInstructionVariant {
    /// An outline.
    #[default]
    Outline,
    /// A rail.
    Rail,
}

/// What a [`DispatchInstruction`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DispatchInstructionEvent {
    /// Acknowledge was pressed.
    Acknowledge,
    /// Reject was pressed.
    Reject,
}

/// an instruction from dispatch to a plant: the target output, the time it takes effect, a note, and keys to acknowledge or reject it.
#[component]
pub fn DispatchInstruction(props: DispatchInstructionProps, cx: Scope<DispatchInstructionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(props.unit).body(props.note).meta(copy::DI_META())
                .variant(Prop::bind(move || match props.variant.get() { DispatchInstructionVariant::Outline => CardVariant::Outline, DispatchInstructionVariant::Rail => CardVariant::Rail }))
                .child(
                    mono_readout().label(copy::DI_TARGET()).value(props.target).unit(copy::DI_MW()).places(6).variant(MonoReadoutVariant::Lcd)
                )
                .child(
                    countdown().label(copy::DI_EFFECTIVE()).target(props.at).units(split(copy::DI_UNITS())).done(copy::DI_NOW()).variant(CountdownVariant::Inline).size(Size::Small)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::DI_ACK()).variant(ButtonVariant::Primary).on_press(move || cx.emit(DispatchInstructionEvent::Acknowledge))
                        )
                        .child(
                            button().label(copy::DI_REJECT()).variant(ButtonVariant::Outline).on_press(move || cx.emit(DispatchInstructionEvent::Reject))
                        )
                )
        })
    })
}
