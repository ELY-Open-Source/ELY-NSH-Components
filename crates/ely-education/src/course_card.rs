//! 0931 CourseCard: one course on a shelf: its cover, title and summary, who teaches it and how long it runs, its level on a tag, how far the learner has got, and a key to enrol or continue. (compose 0ca0a536)

use ely_nsh_base::{CardVariant, ImageVariant, ProgressBarVariant, Size, TagVariant, card, image, progress_bar, tag};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CourseCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CourseCardProps {
    /// The course title.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// One line on what it covers.
    #[prop(default)]
    pub summary: Prop<SharedString>,
    /// Who teaches it and how long it runs.
    #[prop(default)]
    pub teacher: Prop<SharedString>,
    /// The cover picture.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Its level.
    #[prop(default)]
    pub level: Prop<SharedString>,
    /// How far the learner has got, 0 to 100; 0 means not enrolled.
    #[prop(default)]
    pub progress: Prop<f64>,
    /// Outline or ink card.
    #[prop(default)]
    pub variant: Prop<CourseCardVariant>,
}

/// The looks of [`CourseCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CourseCardVariant {
    /// An outlined card.
    #[default]
    Outline,
    /// An ink card.
    Ink,
}

/// What a [`CourseCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CourseCardEvent {
    /// Enrolling was asked for.
    Enroll,
    /// Continuing was asked for.
    Resume,
}

/// one course on a shelf: its cover, title and summary, who teaches it and how long it runs, its level on a tag, how far the learner has got, and a key to enrol or continue.
#[component]
pub fn CourseCard(props: CourseCardProps, cx: Scope<CourseCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            card().title(props.title).body(props.summary).meta(props.teacher)
                .action(Prop::bind(move || SharedString::from(if props.progress.get() > 0.0 { copy::CC_RESUME() } else { copy::CC_ENROLL() })))
                .variant(Prop::bind(move || match props.variant.get() { CourseCardVariant::Outline => CardVariant::Outline, CourseCardVariant::Ink => CardVariant::Ink }))
                .on_action(move || cx.emit(if props.progress.get() > 0.0 { CourseCardEvent::Resume } else { CourseCardEvent::Enroll }))
                .child(
                    image().src(props.src).alt(props.title).fallback(copy::CC_NO_COVER()).ratio(1.78).variant(ImageVariant::Plate)
                )
                .child(
                    tag().label(props.level).variant(TagVariant::Rail).size(Size::Small)
                )
                .child(
                    progress_bar().label(copy::CC_PROGRESS()).value(props.progress).format(copy::CC_FORMAT()).variant(ProgressBarVariant::Cells).size(Size::Small)
                )
        })
    })
}
