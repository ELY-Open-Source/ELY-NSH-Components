//! 2417 EligibilityChecker: a quick self-check: yes-or-no questions one at a time, then whether the person qualifies and a key to start over. (compose 13cd6e1b)

use ely_nsh_base::{ButtonVariant, CalloutVariant, PanelVariant, StackVariant, SurveyQuestionVariant, button, callout, panel, stack, survey_question};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EligibilityChecker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EligibilityCheckerProps {
    /// The questions.
    #[prop(default)]
    pub questions: Prop<Vec<SharedString>>,
    /// The answer each question needs to qualify: 0 yes, 1 no.
    #[prop(default)]
    pub needed: Prop<Vec<u32>>,
    /// A ruled or inset panel.
    #[prop(default)]
    pub variant: Prop<EligibilityCheckerVariant>,
}

/// The looks of [`EligibilityChecker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EligibilityCheckerVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An inset panel.
    Inset,
}

/// What a [`EligibilityChecker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EligibilityCheckerEvent {
    /// The check finished.
    #[args(qualifies)]
    Result(bool),
}

/// a quick self-check: yes-or-no questions one at a time, then whether the person qualifies and a key to start over.
#[component]
pub fn EligibilityChecker(props: EligibilityCheckerProps, cx: Scope<EligibilityCheckerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let answers = signal(Vec::<u32>::new());
            let passed = move || answers.with(|a| props.needed.with(|n| a.iter().zip(n.iter()).all(|(x, y)| x == y)));
            let page = dynamic(move || {
                let at = answers.with(|a| a.len());
                let total = props.questions.with(|q| q.len());
                if at < total {
                    survey_question().question(props.questions.with(|q| q[at].clone())).options(split(copy::EC_ANSWERS()))
                        .progress(SharedString::from(copy::EC_PROGRESS().replace("{n}", &(at + 1).to_string()).replace("{total}", &total.to_string())))
                        .required(copy::EC_REQUIRED()).error(copy::EC_ERROR()).variant(SurveyQuestionVariant::Single)
                        .on_change(move |v: &Vec<u32>| if let Some(x) = v.first() { let x = *x; answers.update(|a| a.push(x)); if answers.with(|a| a.len()) == total { cx.emit(EligibilityCheckerEvent::Result(passed())) } })
                        .into_element()
                } else {
                    stack().variant(StackVariant::Column)
                        .child(callout().title(if passed() { copy::EC_YES() } else { copy::EC_NO() }).body(if passed() { copy::EC_YES_BODY() } else { copy::EC_NO_BODY() })
                            .variant(if passed() { CalloutVariant::Note } else { CalloutVariant::Warning }))
                        .child(button().label(copy::EC_AGAIN()).variant(ButtonVariant::Outline).on_press(move || answers.set(Vec::new())))
                        .into_element()
                }
            });
            panel().title(copy::EC_TITLE()).meta(copy::EC_META())
                .variant(Prop::bind(move || match props.variant.get() { EligibilityCheckerVariant::Ruled => PanelVariant::Ruled, EligibilityCheckerVariant::Inset => PanelVariant::Inset }))
                .child(
                    page
                )
        })
    })
}
