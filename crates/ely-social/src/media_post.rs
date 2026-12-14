//! 1864 MediaPost: a post of photos: the author line, the photos in a carousel that snaps slide by slide with a counter, and the words under them. (compose 514165b9)

use ely_nsh_base::{AvatarVariant, CarouselVariant, Size, StackVariant, TextVariant, avatar, carousel, label, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MediaPost`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MediaPostProps {
    /// Who posted it.
    #[prop(default)]
    pub author: Prop<SharedString>,
    /// When it was posted.
    #[prop(default)]
    pub time: Prop<SharedString>,
    /// The photos.
    #[prop(default)]
    pub images: Prop<Vec<SharedString>>,
    /// Each photo's caption.
    #[prop(default)]
    pub captions: Prop<Vec<SharedString>>,
    /// The words posted with them.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// Full slides or a peek of the next.
    #[prop(default)]
    pub variant: Prop<MediaPostVariant>,
}

/// The looks of [`MediaPost`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MediaPostVariant {
    /// Full slides.
    #[default]
    Full,
    /// A peek of the next.
    Peek,
}

/// What a [`MediaPost`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MediaPostEvent {
    /// The photo shown changed.
    #[args(photo)]
    Page(u32),
}

/// a post of photos: the author line, the photos in a carousel that snaps slide by slide with a counter, and the words under them.
#[component]
pub fn MediaPost(props: MediaPostProps, cx: Scope<MediaPostEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            avatar().name(props.author).variant(AvatarVariant::Round).size(Size::Small)
                        )
                        .child(
                            label().text(props.author).note(props.time)
                        )
                )
                .child(
                    carousel().label(copy::MP_LABEL()).images(props.images).captions(props.captions).value(at).labels(split(copy::MP_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { MediaPostVariant::Full => CarouselVariant::Full, MediaPostVariant::Peek => CarouselVariant::Peek }))
                        .on_change(move |i: &u32| { at.set(*i); cx.emit(MediaPostEvent::Page(*i)) })
                )
                .child(
                    text().text(props.text).variant(TextVariant::Body)
                )
        })
    })
}
