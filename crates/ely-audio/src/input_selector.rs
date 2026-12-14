//! 1331 InputSelector: where a track records from: the audio inputs to pick, mono or stereo, and phantom power for condenser mics. (compose 39f40aa2)

use ely_nsh_base::{RadioGroupVariant, Size, StackVariant, radio_group, segmented_control, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InputSelector`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InputSelectorProps {
    /// The audio inputs.
    #[prop(default)]
    pub inputs: Prop<Vec<SharedString>>,
    /// A line under each input.
    #[prop(default)]
    pub notes: Prop<Vec<SharedString>>,
    /// The input in use.
    #[prop(default)]
    pub chosen: Prop<u32>,
    /// List or card options.
    #[prop(default)]
    pub variant: Prop<InputSelectorVariant>,
}

/// The looks of [`InputSelector`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InputSelectorVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`InputSelector`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InputSelectorEvent {
    /// Another input was chosen.
    #[args(input)]
    Input(u32),
    /// The mode changed: 0 mono, 1 stereo.
    #[args(mode)]
    Channels(u32),
    /// Phantom power was switched.
    #[args(on)]
    Phantom(bool),
}

/// where a track records from: the audio inputs to pick, mono or stereo, and phantom power for condenser mics.
#[component]
pub fn InputSelector(props: InputSelectorProps, cx: Scope<InputSelectorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    radio_group().label(copy::IN_INPUT()).items(props.inputs).hints(props.notes).value(props.chosen).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { InputSelectorVariant::List => RadioGroupVariant::List, InputSelectorVariant::Card => RadioGroupVariant::Card }))
                        .on_change(move |i: &u32| cx.emit(InputSelectorEvent::Input(*i)))
                )
                .child(
                    segmented_control().label(copy::IN_CHANNELS()).items(split(copy::IN_MODES())).size(Size::Small).on_change(move |i: &u32| cx.emit(InputSelectorEvent::Channels(*i)))
                )
                .child(
                    switch().label(copy::IN_PHANTOM()).hint(copy::IN_PHANTOM_HINT()).on(copy::IN_ON()).off(copy::IN_OFF()).size(Size::Small).on_change(move |v: &bool| cx.emit(InputSelectorEvent::Phantom(*v)))
                )
        })
    })
}
