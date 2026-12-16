//! 0852 DoctorRating: rating a doctor after a visit: the doctor named with their face, a score, what went well picked as chips, a review written, and a key to post it once scored. (compose 7c58d73b)

use ely_nsh_base::{ButtonVariant, ChipSelectVariant, HeadingVariant, RatingVariant, StackVariant, avatar, button, chip_select, heading, rating, stack, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DoctorRating`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DoctorRatingProps {
    /// The doctor.
    #[prop(default)]
    pub doctor: Prop<SharedString>,
    /// Their photo.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Outlined or accent chips.
    #[prop(default)]
    pub variant: Prop<DoctorRatingVariant>,
}

/// The looks of [`DoctorRating`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DoctorRatingVariant {
    /// Outlined chips.
    #[default]
    Outline,
    /// Accent chips.
    Accent,
}

/// What a [`DoctorRating`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DoctorRatingEvent {
    /// The rating was posted.
    #[args(score, praise, review)]
    Post(u32, Vec<String>, String),
}

/// rating a doctor after a visit: the doctor named with their face, a score, what went well picked as chips, a review written, and a key to post it once scored.
#[component]
pub fn DoctorRating(props: DoctorRatingProps, cx: Scope<DoctorRatingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let score = signal(0u32);
            let praise = signal(Vec::<String>::new());
            let review = signal(String::new());
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            avatar().name(props.doctor).src(props.src)
                        )
                        .child(
                            heading().text(props.doctor).variant(HeadingVariant::Title)
                        )
                )
                .child(
                    rating().label(copy::DR_SCORE()).value(Prop::bind(move || score.get())).total(5).step(copy::DR_STEP()).format(copy::DR_FORMAT()).variant(RatingVariant::Bars).on_change(move |n: &u32| score.set(*n))
                )
                .child(
                    chip_select().label(copy::DR_PRAISE()).items(split(copy::DR_PRAISES())).value(Prop::bind(move || praise.with(|p| p.iter().map(|x| SharedString::from(x.clone())).collect::<Vec<_>>()))).on_change(move |v: &Vec<String>| praise.set(v.clone()))
                        .variant(Prop::bind(move || match props.variant.get() { DoctorRatingVariant::Outline => ChipSelectVariant::Outline, DoctorRatingVariant::Accent => ChipSelectVariant::Accent }))
                )
                .child(
                    text_area().label(copy::DR_REVIEW()).placeholder(copy::DR_REVIEW_HINT()).max(800).on_change(move |v: &String| review.set(v.clone()))
                )
                .child(
                    button().label(copy::DR_POST()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || score.get() == 0)).on_press(move || cx.emit(DoctorRatingEvent::Post(score.get(), praise.get(), review.get())))
                )
        })
    })
}
