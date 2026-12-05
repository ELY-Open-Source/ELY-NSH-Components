//! SurveyQuestion: a question as a heading over its answers: one choice, several, or a scale read left to right.

use nsh_core::prelude::*;

use super::{
    checkbox_group::checkbox_group,
    radio_group::radio_group,
    segmented_control::segmented_control,
    tokens::{SPACE_SMALL, Size},
    typography::title,
};

/// The look of a [`SurveyQuestion`], which also sets how many answers it takes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SurveyQuestionVariant {
    /// One answer, as radio buttons.
    #[default]
    Default,
    /// Several answers, as checkboxes.
    Multiple,
    /// One answer on an ordered scale, as segments in a row.
    Scale,
}

/// The props of [`SurveyQuestion`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SurveyQuestionProps {
    /// The question.
    #[prop(default)]
    pub question: Prop<SharedString>,
    /// The answers, in order.
    #[prop(default)]
    pub options: Prop<Vec<SharedString>>,
    /// The answers chosen.
    #[prop(default)]
    pub value: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SurveyQuestionVariant>,
    /// The answers' size.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No answer takes input.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`SurveyQuestion`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SurveyQuestionEvent {
    /// The answers chosen changed.
    Change(Vec<SharedString>),
}

/// The question is the answers' group name; the look is fixed when it is built.
#[component]
pub fn SurveyQuestion(
    props: SurveyQuestionProps,
    cx: Scope<SurveyQuestionEvent>,
) -> impl IntoElement {
    let one = move || props.value.with(|v| v.first().cloned().unwrap_or_default());
    let pick = move |v: &SharedString| cx.emit(SurveyQuestionEvent::Change(vec![v.clone()]));
    let answers = match props.variant.get_untracked() {
        SurveyQuestionVariant::Default => radio_group()
            .label(props.question)
            .options(props.options)
            .value(one)
            .size(props.size)
            .disabled(props.disabled)
            .on_change(pick)
            .into_element(),
        SurveyQuestionVariant::Multiple => checkbox_group()
            .label(props.question)
            .options(props.options)
            .value(props.value)
            .size(props.size)
            .disabled(props.disabled)
            .on_change(move |v: &Vec<SharedString>| cx.emit(SurveyQuestionEvent::Change(v.clone())))
            .into_element(),
        SurveyQuestionVariant::Scale => segmented_control()
            .label(props.question)
            .options(props.options)
            .value(one)
            .size(props.size)
            .disabled(props.disabled)
            .on_change(pick)
            .into_element(),
    };
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .child(title(props.question).role(AccessibilityRole::Header))
        .child(answers)
}
