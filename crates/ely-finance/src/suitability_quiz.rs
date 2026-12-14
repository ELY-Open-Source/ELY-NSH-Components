//! 0445 SuitabilityQuiz: the suitability questionnaire one question at a time, progress along a cell bar, back and next stepping through. (compose b5d59089)

use ely_nsh_base::{ButtonVariant, ProgressBarVariant, StackVariant, SurveyQuestionVariant, button, progress_bar, stack, survey_question};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SuitabilityQuiz`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SuitabilityQuizProps {
    /// The questions.
    #[prop(default)]
    pub questions: Prop<Vec<SharedString>>,
    /// Per question, its answers.
    #[prop(default)]
    pub options: Prop<Vec<Vec<SharedString>>>,
    /// Single choice or scale.
    #[prop(default)]
    pub variant: Prop<SuitabilityQuizVariant>,
}

/// The looks of [`SuitabilityQuiz`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SuitabilityQuizVariant {
    /// One answer per question.
    #[default]
    Single,
    /// A scale per question.
    Scale,
}

/// What a [`SuitabilityQuiz`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SuitabilityQuizEvent {
    /// Every question was answered; the answer per question.
    #[args(answers)]
    Finish(Vec<u32>),
}

/// the suitability questionnaire one question at a time, progress along a cell bar, back and next stepping through.
#[component]
pub fn SuitabilityQuiz(props: SuitabilityQuizProps, cx: Scope<SuitabilityQuizEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            let answers = signal(Vec::<u32>::new());
            let count = move || props.questions.with(Vec::len) as u32;
            let chosen = move || answers.with(|a| a.get(at.get() as usize).map(|v| vec![*v]).unwrap_or_default());
            stack().variant(StackVariant::Column)
                .child(
                    progress_bar().label(copy::SQ_PROGRESS()).format(copy::SQ_FORMAT()).variant(ProgressBarVariant::Cells)
                        .value(Prop::bind(move || if count() > 0 { at.get() as f64 / count() as f64 } else { 0.0 }))
                )
                .child(
                    survey_question().required(copy::SQ_REQUIRED()).error(copy::SQ_ERROR())
                        .question(Prop::bind(move || props.questions.with(|q| q.get(at.get() as usize).cloned().unwrap_or_default())))
                        .options(Prop::bind(move || props.options.with(|o| o.get(at.get() as usize).cloned().unwrap_or_default())))
                        .progress(Prop::bind(move || SharedString::from(copy::SQ_COUNTER().replace("{n}", &(at.get() + 1).to_string()).replace("{total}", &count().to_string()))))
                        .value(Prop::bind(chosen))
                        .variant(Prop::bind(move || match props.variant.get() { SuitabilityQuizVariant::Single => SurveyQuestionVariant::Single, SuitabilityQuizVariant::Scale => SurveyQuestionVariant::Scale }))
                        .on_change(move |v: &Vec<u32>| answers.update(|a| { let i = at.get_untracked() as usize; a.resize(a.len().max(i + 1), 0); a[i] = v.first().copied().unwrap_or_default(); }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::SQ_BACK()).variant(ButtonVariant::Quiet).disabled(Prop::bind(move || at.get() == 0)).on_press(move || at.update(|i| *i = i.saturating_sub(1)))
                        )
                        .child(
                            button().label(Prop::bind(move || SharedString::from(if at.get() + 1 >= count() { copy::SQ_FINISH() } else { copy::SQ_NEXT() }))).variant(ButtonVariant::Primary)
                                .disabled(Prop::bind(move || chosen().is_empty()))
                                .on_press(move || if at.get() + 1 >= count() { cx.emit(SuitabilityQuizEvent::Finish(answers.get())) } else { at.update(|i| *i += 1) })
                        )
                )
        })
    })
}
