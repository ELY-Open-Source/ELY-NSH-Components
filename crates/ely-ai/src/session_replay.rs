//! 2636 SessionReplay: replaying a session: the messages up to the moment picked, and a rail to seek through the session by its chapters. (compose 56501100)

use ely_nsh_base::{ScrubberVariant, Size, StackVariant, chat_thread, scrubber, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SessionReplay`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SessionReplayProps {
    /// Each message's author.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// The messages.
    #[prop(default)]
    pub messages: Prop<Vec<SharedString>>,
    /// Each message's second in the session.
    #[prop(default)]
    pub stamps: Prop<Vec<f64>>,
    /// The session's chapters.
    #[prop(default)]
    pub chapters: Prop<Vec<SharedString>>,
    /// Each chapter's start, in seconds.
    #[prop(default)]
    pub marks: Prop<Vec<f64>>,
    /// The session's length, in seconds.
    #[prop(default)]
    pub duration: Prop<f64>,
    /// Chapters or a rail.
    #[prop(default)]
    pub variant: Prop<SessionReplayVariant>,
}

/// The looks of [`SessionReplay`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SessionReplayVariant {
    /// Chapters.
    #[default]
    Chapters,
    /// A rail.
    Rail,
}

/// What a [`SessionReplay`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SessionReplayEvent {
    /// The replay was moved.
    #[args(second)]
    Seek(f64),
}

/// replaying a session: the messages up to the moment picked, and a rail to seek through the session by its chapters.
#[component]
pub fn SessionReplay(props: SessionReplayProps, cx: Scope<SessionReplayEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(props.duration.get_untracked());
            effect(move || at.set(props.duration.get()));
            let upto = move || props.stamps.with(|s| s.iter().filter(|&&t| t <= at.get()).count());
            stack().variant(StackVariant::Column)
                .child(
                    chat_thread().label(copy::SE_TITLE()).me(copy::SE_USER()).labels(split(copy::SE_WORDS())).size(Size::Small)
                        .authors(Prop::bind(move || props.authors.with(|a| a.iter().take(upto()).cloned().collect::<Vec<_>>())))
                        .messages(Prop::bind(move || props.messages.with(|m| m.iter().take(upto()).cloned().collect::<Vec<_>>())))
                )
                .child(
                    scrubber().label(copy::SE_RAIL()).value(Prop::bind(move || at.get())).duration(props.duration).buffered(props.duration).marks(props.marks).chapters(props.chapters).buffer_label(copy::SE_LOADED())
                        .variant(Prop::bind(move || match props.variant.get() { SessionReplayVariant::Chapters => ScrubberVariant::Chapters, SessionReplayVariant::Rail => ScrubberVariant::Rail }))
                        .on_seek(move |t: &f64| { at.set(*t); cx.emit(SessionReplayEvent::Seek(*t)) })
                )
        })
    })
}
