//! 0657 WriteReviewForm: a review of a product: stars on pads, a headline and the review in boxes, refused until it has stars, then sent. (compose bb3b4726)

use ely_nsh_base::{RatingVariant, TextAreaVariant, form, rating, text_area, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WriteReviewForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WriteReviewFormProps {
    /// The product reviewed.
    #[prop(default)]
    pub product: Prop<SharedString>,
    /// The longest the review may be.
    #[prop(default)]
    pub max: Prop<u32>,
    /// Pads or bars for the stars.
    #[prop(default)]
    pub variant: Prop<WriteReviewFormVariant>,
}

/// The looks of [`WriteReviewForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WriteReviewFormVariant {
    /// Star pads.
    #[default]
    Pads,
    /// Star bars.
    Bars,
}

/// What a [`WriteReviewForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WriteReviewFormEvent {
    /// The review was sent.
    #[args(stars, headline, review)]
    Submit(u32, String, String),
}

/// a review of a product: stars on pads, a headline and the review in boxes, refused until it has stars, then sent.
#[component]
pub fn WriteReviewForm(props: WriteReviewFormProps, cx: Scope<WriteReviewFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let stars = signal(0u32);
            let headline = signal(String::new());
            let review = signal(String::new());
            let tried = signal(false);
            form().submit(copy::WR_SUBMIT()).invalid(Prop::bind(move || tried.get() && stars.get() == 0)).message(Prop::bind(move || SharedString::from(if tried.get() && stars.get() == 0 { copy::WR_NEED_STARS() } else { SharedString::default() })))
                .title(Prop::bind(move || SharedString::from(copy::WR_TITLE().replace("{product}", &props.product.get()))))
                .on_submit(move || { tried.set(true); if stars.get() > 0 { cx.emit(WriteReviewFormEvent::Submit(stars.get(), headline.get(), review.get())) } })
                .child(
                    rating().label(copy::WR_STARS()).value(Prop::bind(move || stars.get())).total(5).step(copy::WR_STAR()).format(copy::WR_STARS_OF()).on_change(move |n: &u32| stars.set(*n))
                        .variant(Prop::bind(move || match props.variant.get() { WriteReviewFormVariant::Pads => RatingVariant::Pads, WriteReviewFormVariant::Bars => RatingVariant::Bars }))
                )
                .child(
                    text_field().label(copy::WR_HEADLINE()).placeholder(copy::WR_HEADLINE_HINT()).on_change(move |v: &String| headline.set(v.clone()))
                )
                .child(
                    text_area().label(copy::WR_REVIEW()).placeholder(copy::WR_REVIEW_HINT()).max(props.max).variant(TextAreaVariant::Grow).on_change(move |v: &String| review.set(v.clone()))
                )
        })
    })
}
