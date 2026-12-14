//! 1976 VideoCard: one video in a list: its frame with the running time, the channel's avatar, the title, the channel with views and age, and a more key. (compose 91068e5b)

use ely_nsh_base::{AvatarVariant, IconButtonVariant, IconGlyph, Size, StackVariant, ThumbnailVariant, avatar, icon_button, label, stack, thumbnail};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VideoCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VideoCardProps {
    /// The frame.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The video's title.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Who posted it.
    #[prop(default)]
    pub channel: Prop<SharedString>,
    /// Its running time.
    #[prop(default)]
    pub length: Prop<SharedString>,
    /// Its views and age.
    #[prop(default)]
    pub views: Prop<SharedString>,
    /// A framed or film frame.
    #[prop(default)]
    pub variant: Prop<VideoCardVariant>,
}

/// The looks of [`VideoCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VideoCardVariant {
    /// A frame.
    #[default]
    Frame,
    /// A film frame.
    Film,
}

/// What a [`VideoCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VideoCardEvent {
    /// The video was opened.
    Open,
    /// The more key was pressed.
    More,
}

/// one video in a list: its frame with the running time, the channel's avatar, the title, the channel with views and age, and a more key.
#[component]
pub fn VideoCard(props: VideoCardProps, cx: Scope<VideoCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    thumbnail().src(props.src).label(props.title).duration(props.length).announce(copy::VC_ANNOUNCE()).size(Size::Large)
                        .variant(Prop::bind(move || match props.variant.get() { VideoCardVariant::Frame => ThumbnailVariant::Frame, VideoCardVariant::Film => ThumbnailVariant::Film }))
                        .on_press(move || cx.emit(VideoCardEvent::Open))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            avatar().name(props.channel).variant(AvatarVariant::Round).size(Size::Small)
                        )
                        .child(
                            label().text(props.channel).note(props.views)
                        )
                        .child(
                            icon_button().glyph(IconGlyph::More).label(copy::VC_MORE()).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(VideoCardEvent::More))
                        )
                )
        })
    })
}
