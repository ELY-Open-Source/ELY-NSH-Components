//! 1849 VideoMessage: a video sent in a chat: its poster frame with the length stamped on it, the caption, and a play key that opens the player. (compose 514165b9)

use ely_nsh_base::{StackVariant, TextVariant, ThumbnailVariant, VideoPlayerVariant, dialog, stack, text, thumbnail, video_player};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VideoMessage`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VideoMessageProps {
    /// The video.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Its poster frame.
    #[prop(default)]
    pub poster: Prop<SharedString>,
    /// Its length, as shown.
    #[prop(default)]
    pub length: Prop<SharedString>,
    /// The words sent with it.
    #[prop(default)]
    pub caption: Prop<SharedString>,
    /// A framed or film frame.
    #[prop(default)]
    pub variant: Prop<VideoMessageVariant>,
}

/// The looks of [`VideoMessage`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VideoMessageVariant {
    /// A framed frame.
    #[default]
    Frame,
    /// A film frame.
    Film,
}

/// What a [`VideoMessage`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VideoMessageEvent {
    /// The video was opened.
    Play,
}

/// a video sent in a chat: its poster frame with the length stamped on it, the caption, and a play key that opens the player.
#[component]
pub fn VideoMessage(props: VideoMessageProps, cx: Scope<VideoMessageEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let open = signal(false);
            stack().variant(StackVariant::Column)
                .child(
                    thumbnail().src(props.poster).label(props.caption).duration(props.length).announce(copy::VD_ANNOUNCE())
                        .variant(Prop::bind(move || match props.variant.get() { VideoMessageVariant::Frame => ThumbnailVariant::Frame, VideoMessageVariant::Film => ThumbnailVariant::Film }))
                        .on_press(move || { open.set(true); cx.emit(VideoMessageEvent::Play) })
                )
                .child(
                    text().text(props.caption).variant(TextVariant::Body)
                )
                .child(
                    dialog().open(open).title(copy::VD_TITLE()).on_close(move || open.set(false))
                        .child(
                            video_player().src(props.src).title(props.caption).poster(props.poster).variant(VideoPlayerVariant::Inline)
                        )
                )
        })
    })
}
