//! 1869 CommentItem: one comment: the avatar on a rail, name and time, the text, a like key with its count, a reply key, and a link to its replies. (compose 514165b9)

use ely_nsh_base::{AvatarVariant, ButtonVariant, CaptionVariant, Size, StackVariant, TextVariant, ToggleButtonVariant, avatar, button, caption, label, stack, text, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CommentItem`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CommentItemProps {
    /// Who wrote it.
    #[prop(default)]
    pub author: Prop<SharedString>,
    /// Their photo; empty shows initials.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The comment.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// When it was written.
    #[prop(default)]
    pub time: Prop<SharedString>,
    /// How many liked it.
    #[prop(default)]
    pub likes: Prop<u32>,
    /// How many replies it has; 0 hides the link.
    #[prop(default)]
    pub replies: Prop<u32>,
    /// A round or square avatar.
    #[prop(default)]
    pub variant: Prop<CommentItemVariant>,
}

/// The looks of [`CommentItem`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CommentItemVariant {
    /// A round avatar.
    #[default]
    Round,
    /// A square avatar.
    Square,
}

/// What a [`CommentItem`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CommentItemEvent {
    /// The like changed.
    #[args(liked)]
    Like(bool),
    /// The reply key was pressed.
    Reply,
    /// The replies were opened.
    Replies,
}

/// one comment: the avatar on a rail, name and time, the text, a like key with its count, a reply key, and a link to its replies.
#[component]
pub fn CommentItem(props: CommentItemProps, cx: Scope<CommentItemEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let liked = signal(false);
            let thread = dynamic(move || if props.replies.get() > 0 { button().label(SharedString::from(copy::CT_REPLIES().replace("{n}", &props.replies.get().to_string()))).variant(ButtonVariant::Link).size(Size::Small)
              .on_press(move || cx.emit(CommentItemEvent::Replies)).into_element() } else { caption().text(copy::CT_NO_REPLIES()).variant(CaptionVariant::Note).into_element() });
            stack().variant(StackVariant::Row)
                .child(
                    avatar().name(props.author).src(props.src).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { CommentItemVariant::Round => AvatarVariant::Round, CommentItemVariant::Square => AvatarVariant::Square }))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            label().text(props.author).note(props.time)
                        )
                        .child(
                            text().text(props.text).variant(TextVariant::Body)
                        )
                        .child(
                            stack().variant(StackVariant::Row)
                                .child(
                                    toggle_button().pressed(liked).variant(ToggleButtonVariant::Accent).size(Size::Small)
                                        .label(Prop::bind(move || SharedString::from(copy::CT_LIKES().replace("{n}", &(props.likes.get() + u32::from(liked.get())).to_string()))))
                                        .on_change(move |v: &bool| { liked.set(*v); cx.emit(CommentItemEvent::Like(*v)) })
                                )
                                .child(
                                    button().label(copy::CT_REPLY()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(CommentItemEvent::Reply))
                                )
                        )
                        .child(
                            thread
                        )
                )
        })
    })
}
