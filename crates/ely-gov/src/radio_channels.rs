//! 2503 RadioChannels: the police radio: the channels with who is on each, the signal, and a key held down to talk. (compose 5fb7f096)

use ely_nsh_base::{HoldButtonVariant, RadioGroupVariant, SignalBarsVariant, Size, StackVariant, hold_button, radio_group, signal_bars, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RadioChannels`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RadioChannelsProps {
    /// The channels.
    #[prop(default)]
    pub channels: Prop<Vec<SharedString>>,
    /// Who is on each channel.
    #[prop(default)]
    pub users: Prop<Vec<SharedString>>,
    /// The channel in use.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Signal bars lit, of five.
    #[prop(default)]
    pub signal: Prop<u32>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<RadioChannelsVariant>,
}

/// The looks of [`RadioChannels`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RadioChannelsVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`RadioChannels`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RadioChannelsEvent {
    /// Another channel was chosen.
    #[args(channel)]
    Change(u32),
    /// Talk was held.
    Talk,
}

/// the police radio: the channels with who is on each, the signal, and a key held down to talk.
#[component]
pub fn RadioChannels(props: RadioChannelsProps, cx: Scope<RadioChannelsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    signal_bars().label(copy::RC_SIGNAL()).value(props.signal).total(5).labels(split(copy::RC_BARS())).variant(SignalBarsVariant::Signal).size(Size::Small)
                )
                .child(
                    radio_group().label(copy::RC_CHANNELS()).items(props.channels).hints(props.users).value(props.value)
                        .variant(Prop::bind(move || match props.variant.get() { RadioChannelsVariant::List => RadioGroupVariant::List, RadioChannelsVariant::Card => RadioGroupVariant::Card }))
                        .on_change(move |i: &u32| cx.emit(RadioChannelsEvent::Change(*i)))
                )
                .child(
                    hold_button().label(copy::RC_TALK()).variant(HoldButtonVariant::Confirm).size(Size::Large).on_confirm(move || cx.emit(RadioChannelsEvent::Talk))
                )
        })
    })
}
