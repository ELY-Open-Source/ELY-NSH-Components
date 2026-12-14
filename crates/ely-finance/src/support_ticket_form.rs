//! 0471 SupportTicketForm: a support request: topic, subject, what happened and screenshots attached, sent as one ticket. (compose b5d59089)

use ely_nsh_base::{FormVariant, SelectItem, TextAreaVariant, file_upload, form, select, text_area, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SupportTicketForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SupportTicketFormProps {
    /// Attached file names.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Attached sizes, in bytes.
    #[prop(default)]
    pub sizes: Prop<Vec<f64>>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<SupportTicketFormVariant>,
}

/// The looks of [`SupportTicketForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SupportTicketFormVariant {
    /// A sheet with a header rule.
    #[default]
    Sheet,
    /// Fields only.
    Bare,
}

/// What a [`SupportTicketForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SupportTicketFormEvent {
    /// The ticket was sent.
    #[args(topic, subject, body)]
    Submit(SharedString, SharedString, SharedString),
    /// Attaching was asked for.
    Attach,
    /// An attachment was removed.
    #[args(index)]
    Detach(u32),
}

/// a support request: topic, subject, what happened and screenshots attached, sent as one ticket.
#[component]
pub fn SupportTicketForm(props: SupportTicketFormProps, cx: Scope<SupportTicketFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let topic = signal(Option::<SharedString>::None);
            let subject = signal(SharedString::default());
            let body = signal(SharedString::default());
            let topics = ely_nsh_base::copy::parts(copy::TK_TOPICS()).into_iter().map(|t| SelectItem::new(t.clone(), t)).collect::<Vec<_>>();
            let missing = move || topic.get().is_none() || subject.with(|s| s.is_empty()) || body.with(|b| b.is_empty());
            form().title(copy::TK_TITLE()).submit(copy::TK_SEND())
                .invalid(Prop::bind(missing)).message(Prop::bind(move || SharedString::from(if missing() { copy::TK_MISSING() } else { SharedString::default() })))
                .variant(Prop::bind(move || match props.variant.get() { SupportTicketFormVariant::Sheet => FormVariant::Sheet, SupportTicketFormVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(SupportTicketFormEvent::Submit(topic.get().unwrap_or_default(), subject.get(), body.get())))
                .child(
                    select().label(copy::TK_TOPIC()).items(topics).value(Prop::bind(move || topic.get())).placeholder(copy::TK_PICK()).on_change(move |v: &String| topic.set(Some(v.clone().into())))
                )
                .child(
                    text_field().label(copy::TK_SUBJECT()).value(Prop::bind(move || subject.get())).placeholder(copy::TK_SUBJECT_HINT()).on_change(move |v: &String| subject.set(v.clone().into()))
                )
                .child(
                    text_area().label(copy::TK_BODY()).value(Prop::bind(move || body.get())).placeholder(copy::TK_BODY_HINT()).max(2000u32).variant(TextAreaVariant::Grow).on_change(move |v: &String| body.set(v.clone().into()))
                )
                .child(
                    file_upload().label(copy::TK_FILES()).files(props.files).sizes(props.sizes).limit(10e6).labels(ely_nsh_base::copy::parts_n(copy::TK_FILE_LABELS(), 7).into_iter().map(SharedString::from).collect::<Vec<_>>())
                        .on_choose(move || cx.emit(SupportTicketFormEvent::Attach))
                        .on_remove(move |i: &u32| cx.emit(SupportTicketFormEvent::Detach(*i)))
                )
        })
    })
}
