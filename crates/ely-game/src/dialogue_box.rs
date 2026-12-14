//! 2089 DialogueBox: a character speaking: their portrait and name, the line typed out, the replies to choose from, and a key to skip ahead. (compose d6285785)

use ely_nsh_base::{AvatarVariant, ButtonVariant, CardVariant, HeadingVariant, ListVariant, Size, StackVariant, TextVariant, avatar, button, card, heading, list, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DialogueBox`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DialogueBoxProps {
    /// Who speaks.
    #[prop(default)]
    pub speaker: Prop<SharedString>,
    /// Their portrait.
    #[prop(default)]
    pub portrait: Prop<SharedString>,
    /// What they say.
    #[prop(default)]
    pub line: Prop<SharedString>,
    /// What the player can answer.
    #[prop(default)]
    pub replies: Prop<Vec<SharedString>>,
    /// A card or an ink panel.
    #[prop(default)]
    pub variant: Prop<DialogueBoxVariant>,
}

/// The looks of [`DialogueBox`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DialogueBoxVariant {
    /// A card.
    #[default]
    Card,
    /// An ink panel.
    Ink,
}

/// What a [`DialogueBox`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DialogueBoxEvent {
    /// A reply was chosen.
    #[args(reply)]
    Reply(u32),
    /// The skip key was pressed.
    Skip,
}

/// a character speaking: their portrait and name, the line typed out, the replies to choose from, and a key to skip ahead.
#[component]
pub fn DialogueBox(props: DialogueBoxProps, cx: Scope<DialogueBoxEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            card().variant(Prop::bind(move || match props.variant.get() { DialogueBoxVariant::Card => CardVariant::Outline, DialogueBoxVariant::Ink => CardVariant::Ink }))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            avatar().name(props.speaker).src(props.portrait).variant(AvatarVariant::Square).size(Size::Large)
                        )
                        .child(
                            stack().variant(StackVariant::Column)
                                .child(
                                    heading().text(props.speaker).variant(HeadingVariant::Section)
                                )
                                .child(
                                    text().text(props.line).variant(TextVariant::Body)
                                )
                        )
                )
                .child(
                    list().label(copy::DB_REPLIES()).items(props.replies).variant(ListVariant::Index).on_select(move |i: &u32| cx.emit(DialogueBoxEvent::Reply(*i)))
                )
                .child(
                    button().label(copy::DB_SKIP()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(DialogueBoxEvent::Skip))
                )
        })
    })
}
