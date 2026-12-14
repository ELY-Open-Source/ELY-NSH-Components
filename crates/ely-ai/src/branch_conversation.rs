//! 2545 BranchConversation: branches of a reply: your prompt, the reply on the branch shown with which branch of how many, dots to move between them, and a key to start a branch. (compose 56501100)

use ely_nsh_base::{ButtonVariant, MessageBubbleVariant, PageDotsVariant, Size, StackVariant, button, message_bubble, page_dots, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BranchConversation`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BranchConversationProps {
    /// Your prompt.
    #[prop(default)]
    pub prompt: Prop<SharedString>,
    /// The reply on each branch.
    #[prop(default)]
    pub branches: Prop<Vec<SharedString>>,
    /// The branch shown.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Who replied.
    #[prop(default)]
    pub author: Prop<SharedString>,
    /// Dots or bars.
    #[prop(default)]
    pub variant: Prop<BranchConversationVariant>,
}

/// The looks of [`BranchConversation`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BranchConversationVariant {
    /// Dots.
    #[default]
    Dots,
    /// Bars.
    Bars,
}

/// What a [`BranchConversation`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BranchConversationEvent {
    /// A branch was picked.
    #[args(branch)]
    Switch(u32),
    /// A new branch was started.
    Fork,
}

/// branches of a reply: your prompt, the reply on the branch shown with which branch of how many, dots to move between them, and a key to start a branch.
#[component]
pub fn BranchConversation(props: BranchConversationProps, cx: Scope<BranchConversationEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    message_bubble().text(props.prompt).author(copy::BC_YOU()).variant(MessageBubbleVariant::Outgoing)
                )
                .child(
                    message_bubble().author(props.author).variant(MessageBubbleVariant::Incoming)
                        .text(Prop::bind(move || props.branches.with(|b| b.get(props.value.get() as usize).cloned().unwrap_or_default())))
                        .time(Prop::bind(move || SharedString::from(copy::BC_OF().replace("{n}", &(props.value.get() + 1).to_string()).replace("{total}", &props.branches.with(|b| b.len()).to_string()))))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            page_dots().total(Prop::bind(move || props.branches.with(|b| b.len()) as u32)).value(props.value).label(copy::BC_BRANCHES()).item_label(copy::BC_BRANCH())
                                .variant(Prop::bind(move || match props.variant.get() { BranchConversationVariant::Dots => PageDotsVariant::Dots, BranchConversationVariant::Bars => PageDotsVariant::Bars }))
                                .on_change(move |i: &u32| cx.emit(BranchConversationEvent::Switch(*i)))
                        )
                        .child(
                            button().label(copy::BC_FORK()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(BranchConversationEvent::Fork))
                        )
                )
        })
    })
}
