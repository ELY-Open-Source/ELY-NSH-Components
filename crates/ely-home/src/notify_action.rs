//! 1586 NotifyAction: send a notice: to whom, by push, text or email, and the message. (compose 7fde77d6)

use ely_nsh_base::{ChipSelectVariant, Size, StackVariant, chip_select, segmented_control, stack, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NotifyAction`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NotifyActionProps {
    /// The people who can be told.
    #[prop(default)]
    pub people: Prop<Vec<SharedString>>,
    /// The people chosen.
    #[prop(default)]
    pub chosen: Prop<Vec<SharedString>>,
    /// The message.
    #[prop(default)]
    pub message: Prop<SharedString>,
    /// Outline or accent chips.
    #[prop(default)]
    pub variant: Prop<NotifyActionVariant>,
}

/// The looks of [`NotifyAction`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NotifyActionVariant {
    /// Outline chips.
    #[default]
    Outline,
    /// Accent chips.
    Accent,
}

/// What a [`NotifyAction`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NotifyActionEvent {
    /// The people chosen changed.
    #[args(names)]
    Who(Vec<String>),
    /// The channel changed: 0 push, 1 text, 2 email.
    #[args(channel)]
    Channel(u32),
    /// The message changed.
    #[args(text)]
    Message(String),
}

/// send a notice: to whom, by push, text or email, and the message.
#[component]
pub fn NotifyAction(props: NotifyActionProps, cx: Scope<NotifyActionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    chip_select().label(copy::NA_WHO()).items(props.people).value(props.chosen)
                        .variant(Prop::bind(move || match props.variant.get() { NotifyActionVariant::Outline => ChipSelectVariant::Outline, NotifyActionVariant::Accent => ChipSelectVariant::Accent }))
                        .on_change(move |v: &Vec<String>| cx.emit(NotifyActionEvent::Who(v.clone())))
                )
                .child(
                    segmented_control().label(copy::NA_HOW()).items(split(copy::NA_CHANNELS())).value(0).size(Size::Small).on_change(move |i: &u32| cx.emit(NotifyActionEvent::Channel(*i)))
                )
                .child(
                    text_area().label(copy::NA_MESSAGE()).value(props.message).placeholder(copy::NA_PLACEHOLDER()).on_change(move |t: &String| cx.emit(NotifyActionEvent::Message(t.clone())))
                )
        })
    })
}
