//! 2005 AudiobookPlayer: listening to a book: the cover, title and narrator, the place in the book on a ring, the seek rail, and the transport keys. (compose 91068e5b)

use ely_nsh_base::{CaptionVariant, HeadingVariant, ImageVariant, ProgressRingVariant, ScrubberVariant, Size, StackVariant, TransportKeyVariant, caption, heading, image, progress_ring, scrubber, stack, transport_key};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AudiobookPlayer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AudiobookPlayerProps {
    /// The cover.
    #[prop(default)]
    pub cover: Prop<SharedString>,
    /// The book.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Who reads it.
    #[prop(default)]
    pub narrator: Prop<SharedString>,
    /// The playhead in the chapter, in seconds.
    #[prop(default)]
    pub at: Prop<f64>,
    /// The chapter's length, in seconds.
    #[prop(default)]
    pub length: Prop<f64>,
    /// How much of the book is heard, 0 to 1.
    #[prop(default)]
    pub done: Prop<f64>,
    /// Keys or a strip.
    #[prop(default)]
    pub variant: Prop<AudiobookPlayerVariant>,
}

/// The looks of [`AudiobookPlayer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AudiobookPlayerVariant {
    /// Keys.
    #[default]
    Keys,
    /// A strip.
    Strip,
}

/// What a [`AudiobookPlayer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AudiobookPlayerEvent {
    /// Play or pause was pressed.
    #[args(playing)]
    Play(bool),
    /// The playhead was moved.
    #[args(seconds)]
    Seek(f64),
    /// Rewind (-1) or forward (1) was pressed.
    #[args(direction)]
    Skip(i32),
}

/// listening to a book: the cover, title and narrator, the place in the book on a ring, the seek rail, and the transport keys.
#[component]
pub fn AudiobookPlayer(props: AudiobookPlayerProps, cx: Scope<AudiobookPlayerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let playing = signal(false);
            let head = signal(props.at.get_untracked());
            effect(move || head.set(props.at.get()));
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            image().src(props.cover).alt(props.title).fallback(copy::AU_MISSING()).ratio(0.66).variant(ImageVariant::Plate)
                        )
                        .child(
                            stack().variant(StackVariant::Column)
                                .child(
                                    heading().text(props.title).variant(HeadingVariant::Title)
                                )
                                .child(
                                    caption().variant(CaptionVariant::Note).text(Prop::bind(move || SharedString::from(copy::AU_READ_BY().replace("{name}", &props.narrator.get()))))
                                )
                                .child(
                                    progress_ring().label(copy::AU_BOOK()).format(copy::AU_FORMAT()).size(Size::Small).variant(ProgressRingVariant::Ticks).value(Prop::bind(move || props.done.get().clamp(0.0, 1.0) * 100.0))
                                )
                        )
                )
                .child(
                    scrubber().label(copy::AU_RAIL()).value(Prop::bind(move || head.get())).duration(props.length).buffered(props.length).buffer_label(copy::AU_LOADED()).variant(ScrubberVariant::Rail)
                        .on_seek(move |s: &f64| { head.set(*s); cx.emit(AudiobookPlayerEvent::Seek(*s)) })
                )
                .child(
                    transport_key().labels(split(copy::AU_KEYS())).playing(Prop::bind(move || playing.get()))
                        .variant(Prop::bind(move || match props.variant.get() { AudiobookPlayerVariant::Keys => TransportKeyVariant::Keys, AudiobookPlayerVariant::Strip => TransportKeyVariant::Strip }))
                        .on_play(move || { playing.set(true); cx.emit(AudiobookPlayerEvent::Play(true)) })
                        .on_pause(move || { playing.set(false); cx.emit(AudiobookPlayerEvent::Play(false)) })
                        .on_rewind(move || cx.emit(AudiobookPlayerEvent::Skip(-1)))
                        .on_forward(move || cx.emit(AudiobookPlayerEvent::Skip(1)))
                )
        })
    })
}
