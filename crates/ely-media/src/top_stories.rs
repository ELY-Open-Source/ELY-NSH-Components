//! 1964 TopStories: the lead stories: the first large with its picture and standfirst, the rest as cards in as many columns as fit. (compose 91068e5b)

use ely_nsh_base::{CardGridVariant, CardVariant, ImageVariant, StackVariant, card, card_grid, image, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TopStories`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TopStoriesProps {
    /// The headlines, lead first.
    #[prop(default)]
    pub headlines: Prop<Vec<SharedString>>,
    /// Each one's section.
    #[prop(default)]
    pub sections: Prop<Vec<SharedString>>,
    /// The lead picture.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The lead's standfirst.
    #[prop(default)]
    pub standfirst: Prop<SharedString>,
    /// A grid or masonry.
    #[prop(default)]
    pub variant: Prop<TopStoriesVariant>,
}

/// The looks of [`TopStories`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TopStoriesVariant {
    /// A grid.
    #[default]
    Grid,
    /// Masonry.
    Masonry,
}

/// What a [`TopStories`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TopStoriesEvent {
    /// A story was opened.
    #[args(story)]
    Open(u32),
}

/// the lead stories: the first large with its picture and standfirst, the rest as cards in as many columns as fit.
#[component]
pub fn TopStories(props: TopStoriesProps, cx: Scope<TopStoriesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    card().title(Prop::bind(move || props.headlines.with(|h| h.first().cloned().unwrap_or_default()))).body(props.standfirst).meta(Prop::bind(move || props.sections.with(|s| s.first().cloned().unwrap_or_default()))).action(copy::TS_READ()).variant(CardVariant::Ink)
                        .on_action(move || cx.emit(TopStoriesEvent::Open(0)))
                        .child(
                            image().src(props.src).alt(copy::TS_LEAD()).fallback(copy::TS_MISSING()).ratio(1.78).variant(ImageVariant::Bleed)
                        )
                )
                .child(
                    card_grid().label(copy::TS_TITLE())
                        .titles(Prop::bind(move || props.headlines.with(|h| h.iter().skip(1).cloned().collect::<Vec<_>>())))
                        .meta(Prop::bind(move || props.sections.with(|s| s.iter().skip(1).cloned().collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { TopStoriesVariant::Grid => CardGridVariant::Grid, TopStoriesVariant::Masonry => CardGridVariant::Masonry }))
                        .on_select(move |i: &u32| cx.emit(TopStoriesEvent::Open(*i + 1)))
                )
        })
    })
}
