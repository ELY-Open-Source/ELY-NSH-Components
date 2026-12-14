//! 2499 LostAndFound: lost and found: a search over found items and lost reports, the found items as photos with captions, and a key to report something lost. (compose 13cd6e1b)

use ely_nsh_base::{ButtonVariant, ImageGalleryVariant, SearchBarEvent, StackVariant, button, image_gallery, search_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LostAndFound`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LostAndFoundProps {
    /// The found items' photos.
    #[prop(default)]
    pub photos: Prop<Vec<SharedString>>,
    /// What each item is and where it was found.
    #[prop(default)]
    pub captions: Prop<Vec<SharedString>>,
    /// Recent searches.
    #[prop(default)]
    pub recent: Prop<Vec<SharedString>>,
    /// A grid or a strip.
    #[prop(default)]
    pub variant: Prop<LostAndFoundVariant>,
}

/// The looks of [`LostAndFound`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LostAndFoundVariant {
    /// A grid.
    #[default]
    Grid,
    /// A strip.
    Strip,
}

/// What a [`LostAndFound`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LostAndFoundEvent {
    /// A search was run.
    #[args(scope, query)]
    Search(u32, String),
    /// An item was opened.
    #[args(item)]
    Open(u32),
    /// Report was pressed.
    Report,
}

/// lost and found: a search over found items and lost reports, the found items as photos with captions, and a key to report something lost.
#[component]
pub fn LostAndFound(props: LostAndFoundProps, cx: Scope<LostAndFoundEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    search_bar().placeholder(copy::LF_HINT()).scopes(split(copy::LF_SCOPES())).scope_label(copy::LF_SCOPE()).submit(copy::LF_GO()).recent_heading(copy::LF_RECENT()).recent(props.recent).clear(copy::LF_CLEAR())
                        .on_search(move |e: &SearchBarEvent| { let SearchBarEvent::Search(s, q) = e; cx.emit(LostAndFoundEvent::Search(*s, q.clone())) })
                )
                .child(
                    image_gallery().label(copy::LF_FOUND()).images(props.photos).captions(props.captions).labels(split(copy::LF_GALLERY()))
                        .variant(Prop::bind(move || match props.variant.get() { LostAndFoundVariant::Grid => ImageGalleryVariant::Grid, LostAndFoundVariant::Strip => ImageGalleryVariant::Strip }))
                        .on_open(move |i: &u32| cx.emit(LostAndFoundEvent::Open(*i)))
                )
                .child(
                    button().label(copy::LF_REPORT()).variant(ButtonVariant::Outline).on_press(move || cx.emit(LostAndFoundEvent::Report))
                )
        })
    })
}
