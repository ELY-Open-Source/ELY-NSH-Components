//! 0830 EducationArticleCard: a health article to read: its picture, title and summary, the topic and reading time above, a key to read it, and a chip to save it for later. (compose 7c58d73b)

use ely_nsh_base::{CardVariant, ImageVariant, card, image, toggle_chip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EducationArticleCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EducationArticleCardProps {
    /// The article title.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// One line on what it covers.
    #[prop(default)]
    pub summary: Prop<SharedString>,
    /// Its picture.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Reading time in minutes.
    #[prop(default)]
    pub minutes: Prop<u32>,
    /// The topic.
    #[prop(default)]
    pub topic: Prop<SharedString>,
    /// Framed or bled picture.
    #[prop(default)]
    pub variant: Prop<EducationArticleCardVariant>,
}

/// The looks of [`EducationArticleCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EducationArticleCardVariant {
    /// A framed picture.
    #[default]
    Frame,
    /// A bled picture.
    Bleed,
}

/// What a [`EducationArticleCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EducationArticleCardEvent {
    /// The article was opened.
    Read,
    /// It was saved or unsaved.
    #[args(saved)]
    Save(bool),
}

/// a health article to read: its picture, title and summary, the topic and reading time above, a key to read it, and a chip to save it for later.
#[component]
pub fn EducationArticleCard(props: EducationArticleCardProps, cx: Scope<EducationArticleCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let meta = move || SharedString::from(copy::EA_META().replace("{topic}", &props.topic.get()).replace("{n}", &props.minutes.get().to_string()));
            card().title(props.title).body(props.summary).meta(Prop::bind(meta)).action(copy::EA_READ()).variant(CardVariant::Outline).on_action(move || cx.emit(EducationArticleCardEvent::Read))
                .child(
                    image().src(props.src).alt(props.title).fallback(copy::EA_NO_IMAGE()).ratio(1.78)
                        .variant(Prop::bind(move || match props.variant.get() { EducationArticleCardVariant::Frame => ImageVariant::Frame, EducationArticleCardVariant::Bleed => ImageVariant::Bleed }))
                )
                .child(
                    toggle_chip().label(copy::EA_SAVE()).on_change(move |on: &bool| cx.emit(EducationArticleCardEvent::Save(*on)))
                )
        })
    })
}
