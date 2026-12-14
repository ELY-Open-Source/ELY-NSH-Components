//! 1473 TaskFromComment: turning a comment into a task: the comment, who does it, when it is due, and a key to make the task. (compose dd463052)

use ely_nsh_base::{ButtonVariant, CardVariant, DatePickerVariant, Size, button, card, date_picker, dropdown_menu};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TaskFromComment`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TaskFromCommentProps {
    /// Who wrote the comment.
    #[prop(default)]
    pub author: Prop<SharedString>,
    /// The comment.
    #[prop(default)]
    pub comment: Prop<SharedString>,
    /// The people to assign.
    #[prop(default)]
    pub people: Prop<Vec<SharedString>>,
    /// The due date, as 2026-12-14.
    #[prop(default)]
    pub due: Prop<SharedString>,
    /// Outline or rail card.
    #[prop(default)]
    pub variant: Prop<TaskFromCommentVariant>,
}

/// The looks of [`TaskFromComment`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TaskFromCommentVariant {
    /// An outline card.
    #[default]
    Outline,
    /// A railed card.
    Rail,
}

/// What a [`TaskFromComment`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TaskFromCommentEvent {
    /// Someone was assigned.
    #[args(person)]
    Assign(u32),
    /// The due date changed.
    #[args(date)]
    Due(String),
    /// Make task was pressed.
    Create,
}

/// turning a comment into a task: the comment, who does it, when it is due, and a key to make the task.
#[component]
pub fn TaskFromComment(props: TaskFromCommentProps, cx: Scope<TaskFromCommentEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(props.author).body(props.comment).variant(Prop::bind(move || match props.variant.get() { TaskFromCommentVariant::Outline => CardVariant::Outline, TaskFromCommentVariant::Rail => CardVariant::Rail }))
                .child(
                    dropdown_menu().label(copy::TF_ASSIGN()).trigger(copy::TF_PICK()).checked(copy::TF_CHECKED()).items(props.people).size(Size::Small).on_change(move |i: &u32| cx.emit(TaskFromCommentEvent::Assign(*i)))
                )
                .child(
                    date_picker().label(copy::TF_DUE()).value(props.due).keys(split(copy::TF_KEYS())).weekdays(split(copy::TF_WEEKDAYS())).months(split(copy::TF_MONTHS())).variant(DatePickerVariant::Single).size(Size::Small).on_change(move |d: &String| cx.emit(TaskFromCommentEvent::Due(d.clone())))
                )
                .child(
                    button().label(copy::TF_CREATE()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(TaskFromCommentEvent::Create))
                )
        })
    })
}
