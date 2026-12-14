//! 0603 RecentlyViewed: the products looked at lately as a strip of thumbnails, newest first, cleared in one press to an empty note. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, EmptyStateVariant, HeadingVariant, StackVariant, ThumbnailVariant, button, empty_state, heading, scroll_area, stack, thumbnail};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RecentlyViewed`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RecentlyViewedProps {
    /// Each product's name.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// Each product's photo.
    #[prop(default)]
    pub photos: Prop<Vec<SharedString>>,
    /// Framed or film thumbnails.
    #[prop(default)]
    pub variant: Prop<RecentlyViewedVariant>,
}

/// The looks of [`RecentlyViewed`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RecentlyViewedVariant {
    /// Framed thumbnails.
    #[default]
    Frame,
    /// Film-strip thumbnails.
    Film,
}

/// What a [`RecentlyViewed`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RecentlyViewedEvent {
    /// A product was opened.
    #[args(index)]
    Open(u32),
    /// The history was cleared.
    Clear,
}

/// the products looked at lately as a strip of thumbnails, newest first, cleared in one press to an empty note.
#[component]
pub fn RecentlyViewed(props: RecentlyViewedProps, cx: Scope<RecentlyViewedEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let cleared = signal(false);
            let strip = dynamic(move || if cleared.get() || props.titles.with(|t| t.is_empty()) {
                empty_state().title(copy::RV_EMPTY()).body(copy::RV_EMPTY_BODY()).variant(EmptyStateVariant::Inline).into_element()
            } else {
                scroll_area().label(copy::RV_TITLE()).child(stack().variant(StackVariant::Row).children(props.titles.get().into_iter().enumerate().map(|(i, title)| {
                    thumbnail().src(props.photos.with(|p| p.get(i).cloned().unwrap_or_default())).label(title).announce(copy::RV_OPEN())
                        .variant(match props.variant.get() { RecentlyViewedVariant::Frame => ThumbnailVariant::Frame, RecentlyViewedVariant::Film => ThumbnailVariant::Film })
                        .on_press(move || cx.emit(RecentlyViewedEvent::Open(i as u32)))
                }))).into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(copy::RV_TITLE()).variant(HeadingVariant::Section)
                        )
                        .child(
                            button().label(copy::RV_CLEAR()).variant(ButtonVariant::Link).on_press(move || { cleared.set(true); cx.emit(RecentlyViewedEvent::Clear) })
                        )
                )
                .child(
                    strip
                )
        })
    })
}
