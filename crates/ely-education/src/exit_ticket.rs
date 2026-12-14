//! 0968 ExitTicket: a check at the end of a lesson: how well the learner understood on a scale, one thing they learned, one question they still have, and a key that hands it in. (compose 0ca0a536)

use ely_nsh_base::{FormVariant, SurveyQuestionVariant, TextAreaVariant, form, survey_question, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ExitTicket`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ExitTicketProps {
    /// The lesson just taught.
    #[prop(default)]
    pub lesson: Prop<SharedString>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<ExitTicketVariant>,
}

/// The looks of [`ExitTicket`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ExitTicketVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Bare.
    Bare,
}

/// What a [`ExitTicket`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ExitTicketEvent {
    /// The ticket was handed in.
    #[args(understood, learned, question)]
    Submit(u32, String, String),
}

/// a check at the end of a lesson: how well the learner understood on a scale, one thing they learned, one question they still have, and a key that hands it in.
#[component]
pub fn ExitTicket(props: ExitTicketProps, cx: Scope<ExitTicketEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let level = signal(None::<u32>);
            let learned = signal(String::new());
            let asked = signal(String::new());
            let missing = signal(false);
            let sent = signal(false);
            form().title(props.lesson).submit(copy::ET_SUBMIT()).reset(copy::ET_RESET()).message(Prop::bind(move || SharedString::from(if sent.get() { copy::ET_THANKS() } else { SharedString::default() }))).invalid(Prop::bind(move || missing.get()))
                .variant(Prop::bind(move || match props.variant.get() { ExitTicketVariant::Sheet => FormVariant::Sheet, ExitTicketVariant::Bare => FormVariant::Bare }))
                .on_submit(move || { match level.get() { Some(l) => { missing.set(false); sent.set(true); cx.emit(ExitTicketEvent::Submit(l, learned.get(), asked.get())) } None => missing.set(true) } })
                .on_reset(move || { level.set(None); learned.set(String::new()); asked.set(String::new()); missing.set(false); sent.set(false) })
                .child(
                    survey_question().question(copy::ET_SCALE()).options(split(copy::ET_ANCHORS())).required(copy::ET_REQUIRED()).error(copy::ET_ERROR()).invalid(Prop::bind(move || missing.get())).variant(SurveyQuestionVariant::Scale)
                        .on_change(move |v: &Vec<u32>| { level.set(v.first().copied()); missing.set(false) })
                )
                .child(
                    text_area().label(copy::ET_LEARNED()).placeholder(copy::ET_LEARNED_HINT()).max(280).variant(TextAreaVariant::Fixed).on_change(move |v: &String| learned.set(v.clone()))
                )
                .child(
                    text_area().label(copy::ET_QUESTION()).placeholder(copy::ET_QUESTION_HINT()).max(280).variant(TextAreaVariant::Fixed).on_change(move |v: &String| asked.set(v.clone()))
                )
        })
    })
}
