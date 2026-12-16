//! 0834 PatientMessaging: messages with a care team: who is answering and whether they are in, the usual reply time, the thread, and a field to write and send. (compose 7c58d73b)

use ely_nsh_base::{AvatarVariant, ChatThreadVariant, Size, StackVariant, StatusDotVariant, TextVariant, avatar, chat_thread, composer, stack, status_dot, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PatientMessaging`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PatientMessagingProps {
    /// The care team or clinician.
    #[prop(default)]
    pub team: Prop<SharedString>,
    /// 0 in, 1 away, 2 busy, 3 off.
    #[prop(default)]
    pub status: Prop<u32>,
    /// Each message's author.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// The messages, oldest first.
    #[prop(default)]
    pub messages: Prop<Vec<SharedString>>,
    /// Each message's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// The patient's own author name.
    #[prop(default)]
    pub me: Prop<SharedString>,
    /// Bubbles or log.
    #[prop(default)]
    pub variant: Prop<PatientMessagingVariant>,
}

/// The looks of [`PatientMessaging`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PatientMessagingVariant {
    /// Bubbles.
    #[default]
    Bubbles,
    /// A log.
    Log,
}

/// What a [`PatientMessaging`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PatientMessagingEvent {
    /// A message was sent.
    #[args(text)]
    Send(String),
}

/// messages with a care team: who is answering and whether they are in, the usual reply time, the thread, and a field to write and send.
#[component]
pub fn PatientMessaging(props: PatientMessagingProps, cx: Scope<PatientMessagingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            avatar().name(props.team).variant(AvatarVariant::Square).size(Size::Small)
                        )
                        .child(
                            status_dot().label(Prop::bind(move || split(copy::PM_STATUSES())[props.status.get().min(3) as usize].clone()))
                                .variant(Prop::bind(move || match props.status.get() { 0 => StatusDotVariant::Online, 1 => StatusDotVariant::Idle, 2 => StatusDotVariant::Busy, _ => StatusDotVariant::Offline }))
                        )
                        .child(
                            text().text(copy::PM_REPLY_TIME()).variant(TextVariant::Muted)
                        )
                )
                .child(
                    chat_thread().label(copy::PM_THREAD()).authors(props.authors).messages(props.messages).times(props.times).me(props.me).labels(split(copy::PM_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { PatientMessagingVariant::Bubbles => ChatThreadVariant::Bubbles, PatientMessagingVariant::Log => ChatThreadVariant::Log }))
                )
                .child(
                    composer().label(copy::PM_WRITE()).placeholder(copy::PM_PLACEHOLDER()).max(1000).labels(split(copy::PM_KEYS())).on_send(move |t: &String| cx.emit(PatientMessagingEvent::Send(t.clone())))
                )
        })
    })
}
