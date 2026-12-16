//! 0998 ParentMessage: writing to a student's family: who it goes to and about whom, a template to start from, the message, whether to ask for a reply, and a key that sends it. (compose 06b0671c)

use ely_nsh_base::{ButtonVariant, DescriptionListVariant, SelectItem, SelectVariant, Size, StackVariant, TextAreaVariant, button, checkbox, description_list, select, stack, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ParentMessage`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ParentMessageProps {
    /// Who it goes to.
    #[prop(default)]
    pub guardian: Prop<SharedString>,
    /// The student it is about.
    #[prop(default)]
    pub student: Prop<SharedString>,
    /// Outline or quiet template menu.
    #[prop(default)]
    pub variant: Prop<ParentMessageVariant>,
}

/// The looks of [`ParentMessage`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ParentMessageVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Quiet.
    Quiet,
}

/// What a [`ParentMessage`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ParentMessageEvent {
    /// The message was sent, asking for a reply or not.
    #[args(text, reply)]
    Send(String, bool),
}

/// writing to a student's family: who it goes to and about whom, a template to start from, the message, whether to ask for a reply, and a key that sends it.
#[component]
pub fn ParentMessage(props: ParentMessageProps, cx: Scope<ParentMessageEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let starts = split(copy::PM_TEMPLATE_TEXTS());
            let text = signal(String::new());
            let reply = signal(false);
            stack().variant(StackVariant::Column)
                .child(
                    description_list().title(copy::PM_HEADER()).terms(split(copy::PM_TERMS())).details(Prop::bind(move || vec![props.guardian.get(), props.student.get()])).variant(DescriptionListVariant::Cells)
                )
                .child(
                    select().label(copy::PM_TEMPLATE()).items(split(copy::PM_TEMPLATES()).into_iter().enumerate().map(|(i, t)| SelectItem::new(i.to_string(), t)).collect::<Vec<_>>()).placeholder(copy::PM_PICK()).clear(copy::PM_CLEAR()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ParentMessageVariant::Outline => SelectVariant::Outline, ParentMessageVariant::Quiet => SelectVariant::Quiet }))
                        .on_change(move |v: &String| { if let Some(s) = v.parse::<usize>().ok().and_then(|i| starts.get(i)) { text.set(s.replace("{student}", &props.student.get())) } })
                )
                .child(
                    text_area().label(copy::PM_MESSAGE()).value(Prop::bind(move || SharedString::from(text.get()))).placeholder(copy::PM_HINT()).max(1200).variant(TextAreaVariant::Grow).on_change(move |v: &String| text.set(v.clone()))
                )
                .child(
                    checkbox().label(copy::PM_REPLY()).checked(Prop::bind(move || reply.get())).on_change(move |v: &bool| reply.set(*v))
                )
                .child(
                    button().label(copy::PM_SEND()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || text.with(|t| t.trim().is_empty()))).on_press(move || cx.emit(ParentMessageEvent::Send(text.get(), reply.get())))
                )
        })
    })
}
