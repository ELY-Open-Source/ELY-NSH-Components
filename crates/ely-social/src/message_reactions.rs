//! 1855 MessageReactions: the reactions under a message: each emoji with its count, your own framed, an add key that opens the emoji picker, and who reacted to the one held. (compose 514165b9)

use ely_nsh_base::{EmojiPickerVariant, ReactionBarEvent, ReactionBarVariant, Size, StackVariant, emoji_picker, reaction_bar, spacer, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MessageReactions`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MessageReactionsProps {
    /// The emoji reacted with.
    #[prop(default)]
    pub emojis: Prop<Vec<SharedString>>,
    /// How many reacted with each.
    #[prop(default)]
    pub counts: Prop<Vec<u32>>,
    /// The indexes of your reactions.
    #[prop(default)]
    pub mine: Prop<Vec<u32>>,
    /// Pills or a strip.
    #[prop(default)]
    pub variant: Prop<MessageReactionsVariant>,
}

/// The looks of [`MessageReactions`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MessageReactionsVariant {
    /// Pills.
    #[default]
    Pills,
    /// A strip.
    Strip,
}

/// What a [`MessageReactions`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MessageReactionsEvent {
    /// An emoji was added or toggled.
    #[args(emoji)]
    React(String),
}

/// the reactions under a message: each emoji with its count, your own framed, an add key that opens the emoji picker, and who reacted to the one held.
#[component]
pub fn MessageReactions(props: MessageReactionsProps, cx: Scope<MessageReactionsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let picking = signal(false);
            let shown = dynamic(move || if picking.get() { emoji_picker().label(copy::MR_PICK()).placeholder(copy::MR_FIND()).groups(split(copy::MR_GROUPS())).labels(split(copy::MR_PICK_WORDS())).variant(EmojiPickerVariant::Compact).size(Size::Small)
              .on_select(move |v: &String| { picking.set(false); cx.emit(MessageReactionsEvent::React(v.clone())) }).into_element() } else { spacer().into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    reaction_bar().label(copy::MR_LABEL()).emojis(props.emojis).counts(props.counts).mine(props.mine).labels(split(copy::MR_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { MessageReactionsVariant::Pills => ReactionBarVariant::Pills, MessageReactionsVariant::Strip => ReactionBarVariant::Strip }))
                        .on_toggle(move |e: &ReactionBarEvent| if let ReactionBarEvent::Toggle(i, _) = e { cx.emit(MessageReactionsEvent::React(props.emojis.with(|m| m.get(*i as usize).map(|s| s.to_string()).unwrap_or_default()))) })
                        .on_add(move || picking.update(|p| *p = !*p))
                )
                .child(
                    shown
                )
        })
    })
}
