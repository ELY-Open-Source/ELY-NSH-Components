//! 0846 PreVisitQuestionnaire: questions to answer before a visit, one at a time with how far along, the answers kept as they go, and back, next and send keys. (compose 7c58d73b)

use ely_nsh_base::{PanelVariant, SurveyQuestionVariant, button_group, panel, survey_question};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PreVisitQuestionnaire`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PreVisitQuestionnaireProps {
    /// The questions.
    #[prop(default)]
    pub questions: Prop<Vec<SharedString>>,
    /// Each question's answers.
    #[prop(default)]
    pub options: Prop<Vec<Vec<SharedString>>>,
    /// One answer or several.
    #[prop(default)]
    pub variant: Prop<PreVisitQuestionnaireVariant>,
}

/// The looks of [`PreVisitQuestionnaire`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PreVisitQuestionnaireVariant {
    /// One answer each.
    #[default]
    Single,
    /// Several answers each.
    Multi,
}

/// What a [`PreVisitQuestionnaire`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PreVisitQuestionnaireEvent {
    /// The answers were sent.
    #[args(answers)]
    Send(Vec<Vec<u32>>),
}

/// questions to answer before a visit, one at a time with how far along, the answers kept as they go, and back, next and send keys.
#[component]
pub fn PreVisitQuestionnaire(props: PreVisitQuestionnaireProps, cx: Scope<PreVisitQuestionnaireEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(0usize);
            let answers = signal(Vec::<Vec<u32>>::new());
            let total = move || props.questions.with(|q| q.len());
            let page = dynamic(move || {
                let i = at.get();
                survey_question().question(props.questions.with(|q| q.get(i).cloned().unwrap_or_default())).options(props.options.with(|o| o.get(i).cloned().unwrap_or_default()))
                    .progress(SharedString::from(copy::PQ_PROGRESS().replace("{n}", &(i + 1).to_string()).replace("{total}", &total().to_string())))
                    .value(answers.with(|a| a.get(i).cloned().unwrap_or_default()))
                    .variant(match props.variant.get() { PreVisitQuestionnaireVariant::Single => SurveyQuestionVariant::Single, PreVisitQuestionnaireVariant::Multi => SurveyQuestionVariant::Multi })
                    .on_change(move |v: &Vec<u32>| answers.update(|a| { if a.len() <= i { a.resize(i + 1, Vec::new()) } a[i] = v.clone() }))
                    .into_element()
            });
            panel().title(copy::PQ_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    page
                )
                .child(
                    button_group().label(copy::PQ_ACTIONS()).items(split(copy::PQ_KEYS()))
                        .on_press(move |k: &u32| match *k { 0 => at.set(at.get().saturating_sub(1)), _ if at.get() + 1 < total() => at.set(at.get() + 1), _ => cx.emit(PreVisitQuestionnaireEvent::Send(answers.get())) })
                )
        })
    })
}
