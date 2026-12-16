//! 2528 PromptComposer: the prompt box: a mode to pick between chat, search and agent, the box with its hint for that mode, and the key that sends. (compose 20975926)

use ely_nsh_base::{ComposerVariant, KbdVariant, Size, StackVariant, composer, kbd, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PromptComposer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PromptComposerProps {
    /// The prompt.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The most characters; 0 sets no limit.
    #[prop(default)]
    pub max: Prop<u32>,
    /// A bar or a card.
    #[prop(default)]
    pub variant: Prop<PromptComposerVariant>,
}

/// The looks of [`PromptComposer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PromptComposerVariant {
    /// A bar.
    #[default]
    Bar,
    /// A card.
    Card,
}

/// What a [`PromptComposer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PromptComposerEvent {
    /// The prompt was sent.
    #[args(prompt)]
    Send(String),
    /// A mode was picked.
    #[args(mode)]
    Mode(u32),
    /// Attach was pressed.
    Attach,
}

/// the prompt box: a mode to pick between chat, search and agent, the box with its hint for that mode, and the key that sends.
#[component]
pub fn PromptComposer(props: PromptComposerProps, cx: Scope<PromptComposerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let mode = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::PC_MODE()).items(split(copy::PC_MODES())).value(Prop::bind(move || mode.get())).size(Size::Small)
                        .on_change(move |i: &u32| { mode.set(*i); cx.emit(PromptComposerEvent::Mode(*i)) })
                )
                .child(
                    composer().label(copy::PC_LABEL()).value(props.value).max(props.max).labels(split(copy::PC_WORDS()))
                        .placeholder(Prop::bind(move || split(copy::PC_HINTS()).get(mode.get() as usize).cloned().unwrap_or_default()))
                        .variant(Prop::bind(move || match props.variant.get() { PromptComposerVariant::Bar => ComposerVariant::Bar, PromptComposerVariant::Card => ComposerVariant::Card }))
                        .on_send(move |v: &String| cx.emit(PromptComposerEvent::Send(v.clone())))
                        .on_attach(move || cx.emit(PromptComposerEvent::Attach))
                )
                .child(
                    kbd().keys(split(copy::PC_KEYS())).action(copy::PC_NEWLINE()).variant(KbdVariant::Outline).size(Size::Small)
                )
        })
    })
}
