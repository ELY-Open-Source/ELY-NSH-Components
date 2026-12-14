//! 1375 PlaylistHeader: the top of a playlist: the cover, the name, who made it and what it is for, its track count, length and saves, and keys to play or shuffle. (compose 39f40aa2)

use ely_nsh_base::{ButtonGroupVariant, HeadingVariant, ImageVariant, KpiStripVariant, Size, StackVariant, TextVariant, button_group, heading, image, kpi_strip, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PlaylistHeader`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PlaylistHeaderProps {
    /// The cover picture.
    #[prop(default)]
    pub cover: Prop<SharedString>,
    /// The playlist.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Who made it and what it is for.
    #[prop(default)]
    pub about: Prop<SharedString>,
    /// The track count, length and saves, as shown.
    #[prop(default)]
    pub facts: Prop<Vec<SharedString>>,
    /// Frame or plate cover.
    #[prop(default)]
    pub variant: Prop<PlaylistHeaderVariant>,
}

/// The looks of [`PlaylistHeader`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PlaylistHeaderVariant {
    /// A framed cover.
    #[default]
    Frame,
    /// A plate cover.
    Plate,
}

/// What a [`PlaylistHeader`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PlaylistHeaderEvent {
    /// A key was pressed: 0 play, 1 shuffle.
    #[args(key)]
    Action(u32),
}

/// the top of a playlist: the cover, the name, who made it and what it is for, its track count, length and saves, and keys to play or shuffle.
#[component]
pub fn PlaylistHeader(props: PlaylistHeaderProps, cx: Scope<PlaylistHeaderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    image().src(props.cover).alt(props.name).fallback(copy::PL_NO_COVER()).ratio(1.0)
                        .variant(Prop::bind(move || match props.variant.get() { PlaylistHeaderVariant::Frame => ImageVariant::Frame, PlaylistHeaderVariant::Plate => ImageVariant::Plate }))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            heading().text(props.name).variant(HeadingVariant::Title)
                        )
                        .child(
                            text().variant(TextVariant::Body).text(props.about)
                        )
                        .child(
                            kpi_strip().label(copy::PL_FACTS()).items(split(copy::PL_TERMS())).values(props.facts).variant(KpiStripVariant::Strip)
                        )
                        .child(
                            button_group().label(copy::PL_KEYS_LABEL()).items(split(copy::PL_KEYS())).variant(ButtonGroupVariant::Primary).size(Size::Small).on_press(move |k: &u32| cx.emit(PlaylistHeaderEvent::Action(*k)))
                        )
                )
        })
    })
}
