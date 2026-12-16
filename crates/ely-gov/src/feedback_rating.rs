//! 2428 FeedbackRating: rating a visit: a score, what went well as chips, a comment, and a send key once a score is given. (compose 5fb7f096)

use ely_nsh_base::{ButtonVariant, ChipSelectVariant, PanelVariant, RatingVariant, button, chip_select, panel, rating, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FeedbackRating`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FeedbackRatingProps {
    /// The service rated.
    #[prop(default)]
    pub service: Prop<SharedString>,
    /// Pads or bars.
    #[prop(default)]
    pub variant: Prop<FeedbackRatingVariant>,
}

/// The looks of [`FeedbackRating`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FeedbackRatingVariant {
    /// Pads.
    #[default]
    Pads,
    /// Bars.
    Bars,
}

/// What a [`FeedbackRating`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FeedbackRatingEvent {
    /// The rating was sent.
    #[args(score, tags, comment)]
    Rate(u32, Vec<String>, String),
}

/// rating a visit: a score, what went well as chips, a comment, and a send key once a score is given.
#[component]
pub fn FeedbackRating(props: FeedbackRatingProps, cx: Scope<FeedbackRatingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let score = signal(0u32);
            let tags = signal(Vec::<SharedString>::new());
            let note = signal(SharedString::default());
            panel().title(copy::FR_TITLE()).meta(props.service).variant(PanelVariant::Ruled)
                .child(
                    rating().label(copy::FR_SCORE()).value(Prop::bind(move || score.get())).total(5).step(copy::FR_STEP()).format(copy::FR_FORMAT())
                        .variant(Prop::bind(move || match props.variant.get() { FeedbackRatingVariant::Pads => RatingVariant::Pads, FeedbackRatingVariant::Bars => RatingVariant::Bars }))
                        .on_change(move |v: &u32| score.set(*v))
                )
                .child(
                    chip_select().label(copy::FR_GOOD()).items(split(copy::FR_TAGS())).value(Prop::bind(move || tags.get())).variant(ChipSelectVariant::Accent)
                        .on_change(move |v: &Vec<String>| tags.set(v.iter().map(|t| SharedString::from(t.clone())).collect()))
                )
                .child(
                    text_area().label(copy::FR_NOTE()).value(Prop::bind(move || note.get())).placeholder(copy::FR_NOTE_HINT()).max(300).on_change(move |v: &String| note.set(SharedString::from(v.clone())))
                )
                .child(
                    button().label(copy::FR_SEND()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || score.get() == 0))
                        .on_press(move || cx.emit(FeedbackRatingEvent::Rate(score.get(), tags.get().iter().map(|t| t.to_string()).collect(), note.get().to_string())))
                )
        })
    })
}
