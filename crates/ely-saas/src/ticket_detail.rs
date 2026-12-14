//! 1146 TicketDetail: one ticket: its subject, a status menu, who asked and on what plan, and the conversation with a reply box and a key to resolve. (compose 3f0af7ff)

use ely_nsh_base::{CommentThreadVariant, DescriptionListVariant, HeadingVariant, Size, StackVariant, comment_thread, description_list, dropdown_menu, heading, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TicketDetail`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TicketDetailProps {
    /// The ticket's subject.
    #[prop(default)]
    pub subject: Prop<SharedString>,
    /// Its status: 0 open, 1 pending, 2 solved.
    #[prop(default)]
    pub status: Prop<u32>,
    /// Who asked: name, email, plan.
    #[prop(default)]
    pub requester: Prop<Vec<SharedString>>,
    /// Each message's author.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// The messages, oldest first.
    #[prop(default)]
    pub messages: Prop<Vec<SharedString>>,
    /// When each was sent.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// A thread or margin notes.
    #[prop(default)]
    pub variant: Prop<TicketDetailVariant>,
}

/// The looks of [`TicketDetail`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TicketDetailVariant {
    /// A thread.
    #[default]
    Thread,
    /// Margin notes.
    Margin,
}

/// What a [`TicketDetail`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TicketDetailEvent {
    /// The status was changed.
    #[args(status)]
    Status(u32),
    /// A reply was sent.
    #[args(text)]
    Reply(String),
    /// The ticket was resolved.
    Resolve,
}

/// one ticket: its subject, a status menu, who asked and on what plan, and the conversation with a reply box and a key to resolve.
#[component]
pub fn TicketDetail(props: TicketDetailProps, cx: Scope<TicketDetailEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.subject).variant(HeadingVariant::Title)
                        )
                        .child(
                            dropdown_menu().label(copy::TK_STATUS()).trigger(copy::TK_STATUS()).items(split(copy::TK_STATUSES())).value(props.status).checked(copy::TK_CHECKED()).size(Size::Small).on_change(move |i: &u32| cx.emit(TicketDetailEvent::Status(*i)))
                        )
                )
                .child(
                    description_list().title(copy::TK_REQUESTER()).terms(split(copy::TK_TERMS())).details(props.requester).variant(DescriptionListVariant::Cells)
                )
                .child(
                    comment_thread().label(copy::TK_THREAD()).authors(props.authors).comments(props.messages).times(props.times).labels(split(copy::TK_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { TicketDetailVariant::Thread => CommentThreadVariant::Thread, TicketDetailVariant::Margin => CommentThreadVariant::Margin }))
                        .on_reply(move |v: &String| cx.emit(TicketDetailEvent::Reply(v.clone()))).on_resolve(move || cx.emit(TicketDetailEvent::Resolve))
                )
        })
    })
}
