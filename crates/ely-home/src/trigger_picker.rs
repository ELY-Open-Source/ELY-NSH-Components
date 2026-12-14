//! 1578 TriggerPicker: what starts an automation: time, the sun, where people are, a device or a sensor, each with a line on it, and a key to go on. (compose 7fde77d6)

use ely_nsh_base::{ButtonVariant, RadioGroupVariant, Size, StackVariant, button, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TriggerPicker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TriggerPickerProps {
    /// The trigger kind chosen.
    #[prop(default)]
    pub value: Prop<u32>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<TriggerPickerVariant>,
}

/// The looks of [`TriggerPicker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TriggerPickerVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`TriggerPicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TriggerPickerEvent {
    /// Another kind was chosen.
    #[args(kind)]
    Change(u32),
    /// Next was pressed.
    Next,
}

/// what starts an automation: time, the sun, where people are, a device or a sensor, each with a line on it, and a key to go on.
#[component]
pub fn TriggerPicker(props: TriggerPickerProps, cx: Scope<TriggerPickerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    radio_group().label(copy::TP_LABEL()).items(split(copy::TP_KINDS())).hints(split(copy::TP_HINTS())).value(props.value)
                        .variant(Prop::bind(move || match props.variant.get() { TriggerPickerVariant::List => RadioGroupVariant::List, TriggerPickerVariant::Card => RadioGroupVariant::Card }))
                        .on_change(move |i: &u32| cx.emit(TriggerPickerEvent::Change(*i)))
                )
                .child(
                    button().label(copy::TP_NEXT()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(TriggerPickerEvent::Next))
                )
        })
    })
}
