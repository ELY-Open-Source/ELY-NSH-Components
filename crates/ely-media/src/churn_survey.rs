//! 2049 ChurnSurvey: asking why someone leaves: the reasons to pick from, a line for more, and keys to stay with an offer or to cancel. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, CalloutVariant, StackVariant, SurveyQuestionVariant, TextAreaVariant, button, callout, stack, survey_question, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChurnSurvey`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChurnSurveyProps {
    /// The offer to stay.
    #[prop(default)]
    pub offer: Prop<SharedString>,
    /// Single or several reasons.
    #[prop(default)]
    pub variant: Prop<ChurnSurveyVariant>,
}

/// The looks of [`ChurnSurvey`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChurnSurveyVariant {
    /// One reason.
    #[default]
    Single,
    /// Several reasons.
    Multi,
}

/// What a [`ChurnSurvey`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChurnSurveyEvent {
    /// The offer was taken.
    Stay,
    /// The plan was cancelled.
    #[args(reasons, note)]
    Cancel(Vec<u32>, String),
}

/// asking why someone leaves: the reasons to pick from, a line for more, and keys to stay with an offer or to cancel.
#[component]
pub fn ChurnSurvey(props: ChurnSurveyProps, cx: Scope<ChurnSurveyEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let picked = signal(Vec::<u32>::new());
            let note = signal(SharedString::default());
            let missing = signal(false);
            stack().variant(StackVariant::Column)
                .child(
                    survey_question().question(copy::CH_QUESTION()).options(split(copy::CH_REASONS())).progress("").required(copy::CH_REQUIRED()).error(copy::CH_ERROR())
                        .invalid(Prop::bind(move || missing.get())).value(Prop::bind(move || picked.get()))
                        .variant(Prop::bind(move || match props.variant.get() { ChurnSurveyVariant::Single => SurveyQuestionVariant::Single, ChurnSurveyVariant::Multi => SurveyQuestionVariant::Multi }))
                        .on_change(move |v: &Vec<u32>| { picked.set(v.clone()); missing.set(false) })
                )
                .child(
                    text_area().label(copy::CH_MORE()).placeholder(copy::CH_MORE_HINT()).value(Prop::bind(move || note.get())).max(500u32).variant(TextAreaVariant::Grow)
                        .on_change(move |v: &String| note.set(v.clone().into()))
                )
                .child(
                    callout().title(copy::CH_OFFER()).body(props.offer).variant(CalloutVariant::Note)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::CH_STAY()).variant(ButtonVariant::Primary).on_press(move || cx.emit(ChurnSurveyEvent::Stay))
                        )
                        .child(
                            button().label(copy::CH_CANCEL()).variant(ButtonVariant::Outline)
                                .on_press(move || { let p = picked.get_untracked(); if p.is_empty() { missing.set(true) } else { cx.emit(ChurnSurveyEvent::Cancel(p, note.get_untracked().to_string())) } })
                        )
                )
        })
    })
}
