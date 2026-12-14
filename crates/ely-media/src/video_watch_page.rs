//! 1977 VideoWatchPage: watching a video: the player in theater mode, the title, the channel with a subscribe key, the description folded to three lines, and what plays next. (compose 91068e5b)

use ely_nsh_base::{AvatarVariant, ButtonVariant, HeadingVariant, PlaylistVariant, Size, StackVariant, VideoPlayerVariant, avatar, button, heading, label, playlist, stack, truncate, video_player};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VideoWatchPage`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VideoWatchPageProps {
    /// The video.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Its poster frame.
    #[prop(default)]
    pub poster: Prop<SharedString>,
    /// Its title.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Who posted it.
    #[prop(default)]
    pub channel: Prop<SharedString>,
    /// What it is about.
    #[prop(default)]
    pub description: Prop<SharedString>,
    /// What plays next.
    #[prop(default)]
    pub next: Prop<Vec<SharedString>>,
    /// Each next video's length.
    #[prop(default)]
    pub lengths: Prop<Vec<SharedString>>,
    /// Theater or inline player.
    #[prop(default)]
    pub variant: Prop<VideoWatchPageVariant>,
}

/// The looks of [`VideoWatchPage`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VideoWatchPageVariant {
    /// Theater.
    #[default]
    Theater,
    /// Inline.
    Inline,
}

/// What a [`VideoWatchPage`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VideoWatchPageEvent {
    /// The subscribe key was pressed.
    Subscribe,
    /// A next video was chosen.
    #[args(video)]
    Next(u32),
}

/// watching a video: the player in theater mode, the title, the channel with a subscribe key, the description folded to three lines, and what plays next.
#[component]
pub fn VideoWatchPage(props: VideoWatchPageProps, cx: Scope<VideoWatchPageEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    video_player().src(props.src).title(props.channel).poster(props.poster).labels(split(copy::WP_PLAYER()))
                        .variant(Prop::bind(move || match props.variant.get() { VideoWatchPageVariant::Theater => VideoPlayerVariant::Theater, VideoWatchPageVariant::Inline => VideoPlayerVariant::Inline }))
                )
                .child(
                    heading().text(props.title).variant(HeadingVariant::Title)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            avatar().name(props.channel).variant(AvatarVariant::Ink).size(Size::Small)
                        )
                        .child(
                            label().text(props.channel)
                        )
                        .child(
                            button().label(copy::WP_SUBSCRIBE()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(VideoWatchPageEvent::Subscribe))
                        )
                )
                .child(
                    truncate().text(props.description).lines(3u32).more(copy::WP_MORE()).less(copy::WP_LESS())
                )
                .child(
                    playlist().label(copy::WP_NEXT()).tracks(props.next).durations(props.lengths).value(u32::MAX).count(copy::WP_COUNT()).current_label(copy::WP_CURRENT()).variant(PlaylistVariant::Blocks)
                        .on_select(move |i: &u32| cx.emit(VideoWatchPageEvent::Next(*i)))
                )
        })
    })
}
