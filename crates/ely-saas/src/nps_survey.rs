//! 1144 NpsSurvey: how likely a user is to recommend the product: a 0 to 10 scale, then a follow-up question that fits the score given, sent or dismissed. (compose ffc44666)

use ely_nsh_base::{ButtonVariant, Size, StackVariant, StatCardVariant, SurveyQuestionVariant, button, stack, stat_card, survey_question, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NpsSurvey`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NpsSurveyProps {
    /// The product asked about.
    #[prop(default)]
    pub product: Prop<SharedString>,
    /// A card or ink panel.
    #[prop(default)]
    pub variant: Prop<NpsSurveyVariant>,
}

/// The looks of [`NpsSurvey`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NpsSurveyVariant {
    /// A plate.
    #[default]
    Plate,
    /// Ink.
    Ink,
}

/// What a [`NpsSurvey`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NpsSurveyEvent {
    /// The answers were sent.
    #[args(score, reason)]
    Submit(u32, String),
    /// The survey was put away.
    Dismiss,
}

/// how likely a user is to recommend the product: a 0 to 10 scale, then a follow-up question that fits the score given, sent or dismissed.
#[component]
pub fn NpsSurvey(props: NpsSurveyProps, cx: Scope<NpsSurveyEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let score = signal(None::<u32>);
            let reason = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let follow = dynamic(move || match score.get() { None => stack().variant(StackVariant::Column).into_element(), Some(s) => stack().variant(StackVariant::Column)
                .child(text_area().label(SharedString::from(ely_nsh_base::copy::parts(copy::NP_FOLLOW()).into_iter().nth(if s <= 6 { 0 } else if s <= 8 { 1 } else { 2 }).unwrap_or_default())).max(500).value(reason.get()).on_change(move |v: &String| reason.set(v.clone())))
                .child(button().label(copy::NP_SEND()).variant(ButtonVariant::Primary).on_press(move || cx.emit(NpsSurveyEvent::Submit(s, reason.get()))))
                .into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    stat_card().label(copy::NP_TITLE()).value(Prop::bind(move || score.get().map(|s| SharedString::from(s.to_string())).unwrap_or_else(|| SharedString::from("—")))).period(copy::NP_PERIOD()).up(copy::NP_UP()).down(copy::NP_DOWN())
                        .variant(Prop::bind(move || match props.variant.get() { NpsSurveyVariant::Plate => StatCardVariant::Plate, NpsSurveyVariant::Ink => StatCardVariant::Ink }))
                )
                .child(
                    survey_question().question(Prop::bind(move || SharedString::from(copy::NP_ASK().replace("{product}", &props.product.get())))).options(split(copy::NP_ANCHORS())).variant(SurveyQuestionVariant::Scale)
                        .value(Prop::bind(move || score.get().into_iter().collect::<Vec<_>>())).on_change(move |v: &Vec<u32>| score.set(v.first().copied()))
                )
                .child(
                    follow
                )
                .child(
                    button().label(copy::NP_LATER()).variant(ButtonVariant::Link).size(Size::Small).on_press(move || cx.emit(NpsSurveyEvent::Dismiss))
                )
        })
    })
}
