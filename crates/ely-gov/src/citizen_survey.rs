//! 2524 CitizenSurvey: a citizen survey: the questions as steps, one question at a time with its answers, back and next keys, and a send key at the end. (compose 13cd6e1b)

use ely_nsh_base::{ButtonVariant, StackVariant, StepIndicatorVariant, SurveyQuestionVariant, button, stack, step_indicator, survey_question};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CitizenSurvey`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CitizenSurveyProps {
    /// The questions.
    #[prop(default)]
    pub questions: Prop<Vec<SharedString>>,
    /// Each question's answers.
    #[prop(default)]
    pub options: Prop<Vec<Vec<SharedString>>>,
    /// Stops or numbered steps.
    #[prop(default)]
    pub variant: Prop<CitizenSurveyVariant>,
}

/// The looks of [`CitizenSurvey`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CitizenSurveyVariant {
    /// Stops.
    #[default]
    Stops,
    /// Numbered steps.
    Numbered,
}

/// What a [`CitizenSurvey`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CitizenSurveyEvent {
    /// The answers were sent.
    #[args(answers)]
    Submit(Vec<u32>),
}

/// a citizen survey: the questions as steps, one question at a time with its answers, back and next keys, and a send key at the end.
#[component]
pub fn CitizenSurvey(props: CitizenSurveyProps, cx: Scope<CitizenSurveyEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0usize);
            let answers = signal(Vec::<Option<u32>>::new());
            let total = move || props.questions.with(|q| q.len());
            let chosen = move || answers.with(|a| a.get(at.get()).copied().flatten());
            let page = dynamic(move || {
                let i = at.get();
                survey_question().question(props.questions.with(|q| q.get(i).cloned().unwrap_or_default())).options(props.options.with(|o| o.get(i).cloned().unwrap_or_default()))
                    .progress(SharedString::from(copy::CZ_PROGRESS().replace("{n}", &(i + 1).to_string()).replace("{total}", &total().to_string())))
                    .value(chosen().into_iter().collect::<Vec<_>>()).variant(SurveyQuestionVariant::Single)
                    .on_change(move |v: &Vec<u32>| { let x = v.first().copied(); answers.update(|a| { if a.len() <= i { a.resize(i + 1, None) }; a[i] = x }) })
                    .into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    step_indicator().items(Prop::bind(move || (1..=total()).map(|n| SharedString::from(n.to_string())).collect::<Vec<_>>())).value(Prop::bind(move || at.get() as u32)).step_label(copy::CZ_STEP()).complete(copy::CZ_COMPLETE()).current(copy::CZ_CURRENT()).upcoming(copy::CZ_UPCOMING())
                        .variant(Prop::bind(move || match props.variant.get() { CitizenSurveyVariant::Stops => StepIndicatorVariant::Stops, CitizenSurveyVariant::Numbered => StepIndicatorVariant::Numbered }))
                )
                .child(
                    page
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::CZ_BACK()).variant(ButtonVariant::Outline).disabled(Prop::bind(move || at.get() == 0)).on_press(move || at.update(|a| *a = a.saturating_sub(1)))
                        )
                        .child(
                            button().label(Prop::bind(move || SharedString::from(if at.get() + 1 >= total() { copy::CZ_SEND() } else { copy::CZ_NEXT() }))).variant(ButtonVariant::Primary).disabled(Prop::bind(move || chosen().is_none()))
                                .on_press(move || if at.get() + 1 >= total() { cx.emit(CitizenSurveyEvent::Submit(answers.with(|a| a.iter().map(|x| x.unwrap_or(0)).collect()))) } else { at.update(|a| *a += 1) })
                        )
                )
        })
    })
}
