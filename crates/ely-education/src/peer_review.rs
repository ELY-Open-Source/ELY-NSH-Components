//! 0965 PeerReview: reviewing a classmate's work: the piece and its author, a score for each criterion on a row of steps, a comment box, and a key that sends the review once every criterion is scored. (compose 06b0671c)

use ely_nsh_base::{ButtonVariant, HeadingVariant, RatingVariant, Size, StackVariant, TextAreaVariant, button, heading, rating, stack, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PeerReview`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PeerReviewProps {
    /// The work under review.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Who made it; hidden for blind reviews.
    #[prop(default)]
    pub author: Prop<SharedString>,
    /// What it is scored on.
    #[prop(default)]
    pub criteria: Prop<Vec<SharedString>>,
    /// Pads or bars.
    #[prop(default)]
    pub variant: Prop<PeerReviewVariant>,
}

/// The looks of [`PeerReview`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PeerReviewVariant {
    /// Pads.
    #[default]
    Pads,
    /// Bars.
    Bars,
}

/// What a [`PeerReview`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PeerReviewEvent {
    /// The review was sent.
    #[args(scores, comment)]
    Submit(Vec<u32>, String),
}

/// reviewing a classmate's work: the piece and its author, a score for each criterion on a row of steps, a comment box, and a key that sends the review once every criterion is scored.
#[component]
pub fn PeerReview(props: PeerReviewProps, cx: Scope<PeerReviewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let scores = signal(Vec::<u32>::new());
            let note = signal(String::new());
            effect(move || scores.set(vec![0; props.criteria.with(|c| c.len())]));
            let rows = dynamic(move || {
                let look = match props.variant.get() { PeerReviewVariant::Pads => RatingVariant::Pads, PeerReviewVariant::Bars => RatingVariant::Bars };
                stack().variant(StackVariant::Column)
                    .children(props.criteria.get().into_iter().enumerate().map(move |(i, c)| rating().label(c).total(5).step(copy::PR_STEP()).format(copy::PR_FORMAT()).variant(look).size(Size::Small)
                        .on_change(move |v: &u32| scores.update(|s| { if let Some(x) = s.get_mut(i) { *x = *v } }))))
                    .into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.title).index(Prop::bind(move || SharedString::from(if props.author.with(|a| a.is_empty()) { copy::PR_BLIND().to_string() } else { copy::PR_BY().replace("{name}", &props.author.get()) }))).variant(HeadingVariant::Section)
                )
                .child(
                    rows
                )
                .child(
                    text_area().label(copy::PR_COMMENT()).placeholder(copy::PR_HINT()).max(1000).variant(TextAreaVariant::Grow).on_change(move |v: &String| note.set(v.clone()))
                )
                .child(
                    button().label(copy::PR_SEND()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || scores.with(|s| s.iter().any(|x| *x == 0))))
                        .on_press(move || cx.emit(PeerReviewEvent::Submit(scores.get(), note.get())))
                )
        })
    })
}
