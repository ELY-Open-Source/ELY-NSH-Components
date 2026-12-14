//! 1912 JoinRequest: one request to join a group: the person and how long they have had an account, their answers to the entry questions, and approve and decline keys. (compose 514165b9)

use ely_nsh_base::{AvatarVariant, ButtonVariant, DescriptionListVariant, StackVariant, avatar, button, description_list, label, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`JoinRequest`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct JoinRequestProps {
    /// Who asked.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// How long they have had an account.
    #[prop(default)]
    pub since: Prop<SharedString>,
    /// The entry questions.
    #[prop(default)]
    pub questions: Prop<Vec<SharedString>>,
    /// Their answers.
    #[prop(default)]
    pub answers: Prop<Vec<SharedString>>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<JoinRequestVariant>,
}

/// The looks of [`JoinRequest`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum JoinRequestVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// What a [`JoinRequest`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum JoinRequestEvent {
    /// The request was approved.
    Approve,
    /// The request was declined.
    Decline,
}

/// one request to join a group: the person and how long they have had an account, their answers to the entry questions, and approve and decline keys.
#[component]
pub fn JoinRequest(props: JoinRequestProps, cx: Scope<JoinRequestEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            avatar().name(props.name).variant(AvatarVariant::Square)
                        )
                        .child(
                            label().text(props.name).note(Prop::bind(move || SharedString::from(copy::JR_SINCE().replace("{time}", &props.since.get()))))
                        )
                )
                .child(
                    description_list().title(copy::JR_ANSWERS()).terms(props.questions).details(props.answers)
                        .variant(Prop::bind(move || match props.variant.get() { JoinRequestVariant::Rows => DescriptionListVariant::Rows, JoinRequestVariant::Cells => DescriptionListVariant::Cells }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::JR_DECLINE()).variant(ButtonVariant::Outline).on_press(move || cx.emit(JoinRequestEvent::Decline))
                        )
                        .child(
                            button().label(copy::JR_APPROVE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(JoinRequestEvent::Approve))
                        )
                )
        })
    })
}
