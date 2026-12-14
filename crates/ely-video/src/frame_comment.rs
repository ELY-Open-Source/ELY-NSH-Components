//! 1464 FrameComment: a comment pinned to one frame: the frame with its timecode, and the box to write and send the note. (compose dd463052)

use ely_nsh_base::{ComposerVariant, FrameVariant, ImageVariant, StackVariant, composer, frame, image, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FrameComment`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FrameCommentProps {
    /// The frame.
    #[prop(default)]
    pub frame: Prop<SharedString>,
    /// The frame's timecode, as shown.
    #[prop(default)]
    pub timecode: Prop<SharedString>,
    /// A bar or card box.
    #[prop(default)]
    pub variant: Prop<FrameCommentVariant>,
}

/// The looks of [`FrameComment`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FrameCommentVariant {
    /// A bar.
    #[default]
    Bar,
    /// A card.
    Card,
}

/// What a [`FrameComment`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FrameCommentEvent {
    /// The note was sent.
    #[args(text)]
    Send(String),
}

/// a comment pinned to one frame: the frame with its timecode, and the box to write and send the note.
#[component]
pub fn FrameComment(props: FrameCommentProps, cx: Scope<FrameCommentEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    frame().tag(props.timecode).variant(FrameVariant::Ruler)
                        .child(
                            image().src(props.frame).alt(copy::FC_FRAME()).ratio(1.78).variant(ImageVariant::Bleed)
                        )
                )
                .child(
                    composer().label(copy::FC_NOTE()).placeholder(copy::FC_PLACEHOLDER()).max(500).labels(split(copy::FC_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { FrameCommentVariant::Bar => ComposerVariant::Bar, FrameCommentVariant::Card => ComposerVariant::Card }))
                        .on_send(move |t: &String| cx.emit(FrameCommentEvent::Send(t.clone())))
                )
        })
    })
}
