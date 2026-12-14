//! 0835 SurveyPrompt: a short satisfaction survey after a visit: a star score, a comment asked for when the score is low, and keys to send or not now. (compose 3d84b62d)

use ely_nsh_base::{PanelVariant, RatingVariant, Size, TextAreaVariant, button_group, panel, rating, stack, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SurveyPrompt`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SurveyPromptProps {
    /// The visit asked about.
    #[prop(default)]
    pub visit: Prop<SharedString>,
    /// Pad or bar steps.
    #[prop(default)]
    pub variant: Prop<SurveyPromptVariant>,
}

/// The looks of [`SurveyPrompt`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SurveyPromptVariant {
    /// Pads.
    #[default]
    Pads,
    /// Bars.
    Bars,
}

/// What a [`SurveyPrompt`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SurveyPromptEvent {
    /// The survey was sent.
    #[args(score, comment)]
    Send(u32, String),
    /// Not now was chosen.
    Later,
}

/// a short satisfaction survey after a visit: a star score, a comment asked for when the score is low, and keys to send or not now.
#[component]
pub fn SurveyPrompt(props: SurveyPromptProps, cx: Scope<SurveyPromptEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let score = signal(0u32);
            let comment = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let ask = dynamic(move || if score.get() == 0 || score.get() > 3 { stack().into_element() } else {
                text_area().label(copy::SP_COMMENT()).placeholder(copy::SP_COMMENT_HINT()).max(500).variant(TextAreaVariant::Grow).on_change(move |v: &String| comment.set(v.clone())).into_element()
            });
            panel().title(copy::SP_TITLE()).meta(props.visit).variant(PanelVariant::Inset)
                .child(
                    rating().label(copy::SP_SCORE()).value(Prop::bind(move || score.get())).total(5).step(copy::SP_STEP()).format(copy::SP_FORMAT()).size(Size::Large).on_change(move |n: &u32| score.set(*n))
                        .variant(Prop::bind(move || match props.variant.get() { SurveyPromptVariant::Pads => RatingVariant::Pads, SurveyPromptVariant::Bars => RatingVariant::Bars }))
                )
                .child(
                    ask
                )
                .child(
                    button_group().label(copy::SP_ACTIONS()).items(split(copy::SP_KEYS()))
                        .on_press(move |i: &u32| cx.emit(if *i == 0 { SurveyPromptEvent::Send(score.get(), comment.get()) } else { SurveyPromptEvent::Later }))
                )
        })
    })
}
