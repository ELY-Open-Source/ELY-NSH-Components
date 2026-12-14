//! 1843 ChatList: the chats under a title with a new-chat key: each name, last line and time, unread counts and pinned and muted marks. (compose 514165b9)

use ely_nsh_base::{ConversationListVariant, HeadingVariant, IconButtonVariant, IconGlyph, StackVariant, conversation_list, heading, icon_button, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChatList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChatListProps {
    /// Each chat's name.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each chat's last message.
    #[prop(default)]
    pub previews: Prop<Vec<SharedString>>,
    /// Each chat's last time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Each chat's unread count; 0 shows none.
    #[prop(default)]
    pub unread: Prop<Vec<u32>>,
    /// Each chat's marks: 1 pinned, 2 muted, 3 both.
    #[prop(default)]
    pub marks: Prop<Vec<u32>>,
    /// Rows or dense rows.
    #[prop(default)]
    pub variant: Prop<ChatListVariant>,
}

/// The looks of [`ChatList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChatListVariant {
    /// Rows.
    #[default]
    Rows,
    /// Dense rows.
    Dense,
}

/// What a [`ChatList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChatListEvent {
    /// A chat was opened.
    #[args(chat)]
    Select(u32),
    /// The new-chat key was pressed.
    Compose,
}

/// the chats under a title with a new-chat key: each name, last line and time, unread counts and pinned and muted marks.
#[component]
pub fn ChatList(props: ChatListProps, cx: Scope<ChatListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(copy::CL_TITLE()).variant(HeadingVariant::Title)
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Edit).label(copy::CL_NEW()).variant(IconButtonVariant::Quiet).on_press(move || cx.emit(ChatListEvent::Compose))
                        )
                )
                .child(
                    conversation_list().label(copy::CL_LABEL()).names(props.names).previews(props.previews).times(props.times).unread(props.unread).marks(props.marks).labels(split(copy::CL_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { ChatListVariant::Rows => ConversationListVariant::Rows, ChatListVariant::Dense => ConversationListVariant::Dense }))
                        .on_select(move |i: &u32| cx.emit(ChatListEvent::Select(*i)))
                )
        })
    })
}
