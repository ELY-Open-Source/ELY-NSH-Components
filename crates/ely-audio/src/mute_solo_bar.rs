//! 1297 MuteSoloBar: mute and solo for every channel in two rows of keys, with a count of what is muted and soloed and a key to clear both. (compose 39f40aa2)

use ely_nsh_base::{ButtonVariant, SilkscreenLabelVariant, Size, StackVariant, TextVariant, ToggleButtonVariant, button, silkscreen_label, stack, text, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MuteSoloBar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MuteSoloBarProps {
    /// The channel names.
    #[prop(default)]
    pub channels: Prop<Vec<SharedString>>,
    /// The channels muted.
    #[prop(default)]
    pub muted: Prop<Vec<u32>>,
    /// The channels soloed.
    #[prop(default)]
    pub soloed: Prop<Vec<u32>>,
    /// Ink or accent keys.
    #[prop(default)]
    pub variant: Prop<MuteSoloBarVariant>,
}

/// The looks of [`MuteSoloBar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MuteSoloBarVariant {
    /// Ink keys.
    #[default]
    Ink,
    /// Accent keys.
    Accent,
}

/// What a [`MuteSoloBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MuteSoloBarEvent {
    /// A mute key was pressed.
    #[args(channel, on)]
    Mute(u32, bool),
    /// A solo key was pressed.
    #[args(channel, on)]
    Solo(u32, bool),
    /// Clear was pressed.
    Clear,
}

/// mute and solo for every channel in two rows of keys, with a count of what is muted and soloed and a key to clear both.
#[component]
pub fn MuteSoloBar(props: MuteSoloBarProps, cx: Scope<MuteSoloBarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let mutes = signal(props.muted.get_untracked());
            effect(move || mutes.set(props.muted.get()));
            let solos = signal(props.soloed.get_untracked());
            effect(move || solos.set(props.soloed.get()));
            let flip = |set: Signal<Vec<u32>>, i: u32, on: bool| set.update(|s| if on { if !s.contains(&i) { s.push(i) } } else { s.retain(|x| *x != i) });
            let row = move |solo: bool| dynamic(move || stack().variant(StackVariant::Row).children(props.channels.get().into_iter().enumerate().map(move |(i, c)| { let i = i as u32; let set = if solo { solos } else { mutes };
                toggle_button().label(c).pressed(set.with(|s| s.contains(&i))).size(Size::Small)
                    .variant(match props.variant.get() { MuteSoloBarVariant::Ink => ToggleButtonVariant::Ink, MuteSoloBarVariant::Accent => ToggleButtonVariant::Accent })
                    .on_change(move |v: &bool| { flip(set, i, *v); cx.emit(if solo { MuteSoloBarEvent::Solo(i, *v) } else { MuteSoloBarEvent::Mute(i, *v) }) }) })).into_element());
            let count = move || SharedString::from(copy::MS_COUNT().replace("{muted}", &mutes.with(|m| m.len()).to_string()).replace("{soloed}", &solos.with(|s| s.len()).to_string()));
            stack().variant(StackVariant::Column)
                .child(
                    silkscreen_label().text(copy::MS_MUTE()).variant(SilkscreenLabelVariant::Arrow).size(Size::Small)
                )
                .child(
                    row(false)
                )
                .child(
                    silkscreen_label().text(copy::MS_SOLO()).variant(SilkscreenLabelVariant::Arrow).size(Size::Small)
                )
                .child(
                    row(true)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            text().variant(TextVariant::Muted).text(Prop::bind(count))
                        )
                        .child(
                            button().label(copy::MS_CLEAR()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || { mutes.set(vec![]); solos.set(vec![]); cx.emit(MuteSoloBarEvent::Clear) })
                        )
                )
        })
    })
}
