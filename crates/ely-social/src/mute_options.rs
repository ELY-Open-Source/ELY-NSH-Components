//! 1945 MuteOptions: quieting a chat: for how long, what to quiet among messages, calls and mentions, and the mute key. (compose 514165b9)

use ely_nsh_base::{ButtonVariant, CheckboxGroupVariant, HeadingVariant, RadioGroupVariant, Size, StackVariant, button, checkbox_group, heading, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MuteOptions`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MuteOptionsProps {
    /// The chat being quieted.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<MuteOptionsVariant>,
}

/// The looks of [`MuteOptions`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MuteOptionsVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`MuteOptions`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MuteOptionsEvent {
    /// The chat was muted: 0 8 hours, 1 1 week, 2 always.
    #[args(span)]
    Mute(u32),
    /// What to quiet changed.
    #[args(kinds)]
    Kinds(Vec<String>),
}

/// quieting a chat: for how long, what to quiet among messages, calls and mentions, and the mute key.
#[component]
pub fn MuteOptions(props: MuteOptionsProps, cx: Scope<MuteOptionsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let span = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    heading().variant(HeadingVariant::Section).text(Prop::bind(move || SharedString::from(copy::MO_TITLE().replace("{name}", &props.name.get()))))
                )
                .child(
                    radio_group().label(copy::MO_SPAN()).items(split(copy::MO_SPANS())).value(span).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { MuteOptionsVariant::List => RadioGroupVariant::List, MuteOptionsVariant::Card => RadioGroupVariant::Card }))
                        .on_change(move |i: &u32| span.set(*i))
                )
                .child(
                    checkbox_group().label(copy::MO_WHAT()).items(split(copy::MO_KINDS())).value(split(copy::MO_KINDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { MuteOptionsVariant::List => CheckboxGroupVariant::List, MuteOptionsVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| cx.emit(MuteOptionsEvent::Kinds(v.clone())))
                )
                .child(
                    button().label(copy::MO_MUTE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(MuteOptionsEvent::Mute(span.get_untracked())))
                )
        })
    })
}
