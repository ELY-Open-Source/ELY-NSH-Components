//! 1996 EpisodeRow: one episode in a list: a play key, the title with date and length, a bar of how much is played, a download key and a more key. (compose 91068e5b)

use ely_nsh_base::{IconButtonVariant, IconGlyph, ProgressBarVariant, Size, StackVariant, icon_button, label, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EpisodeRow`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EpisodeRowProps {
    /// The episode.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// When it came out.
    #[prop(default)]
    pub date: Prop<SharedString>,
    /// How long it runs.
    #[prop(default)]
    pub length: Prop<SharedString>,
    /// How much is played, 0 to 1.
    #[prop(default)]
    pub played: Prop<f64>,
    /// It is playing.
    #[prop(default)]
    pub playing: Prop<bool>,
    /// A fill or cells bar.
    #[prop(default)]
    pub variant: Prop<EpisodeRowVariant>,
}

/// The looks of [`EpisodeRow`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EpisodeRowVariant {
    /// A fill bar.
    #[default]
    Fill,
    /// A cells bar.
    Cells,
}

/// What a [`EpisodeRow`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EpisodeRowEvent {
    /// Play or pause was pressed.
    #[args(playing)]
    Play(bool),
    /// The download key was pressed.
    Download,
    /// The more key was pressed.
    More,
}

/// one episode in a list: a play key, the title with date and length, a bar of how much is played, a download key and a more key.
#[component]
pub fn EpisodeRow(props: EpisodeRowProps, cx: Scope<EpisodeRowEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let on = signal(props.playing.get_untracked());
            effect(move || on.set(props.playing.get()));
            stack().variant(StackVariant::Row)
                .child(
                    icon_button().variant(IconButtonVariant::Primary).size(Size::Small)
                        .glyph(Prop::bind(move || if on.get() { IconGlyph::Pause } else { IconGlyph::Play }))
                        .label(Prop::bind(move || SharedString::from(if on.get() { copy::ER_PAUSE() } else { copy::ER_PLAY() })))
                        .on_press(move || { let v = !on.get_untracked(); on.set(v); cx.emit(EpisodeRowEvent::Play(v)) })
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            label().text(props.title).note(Prop::bind(move || SharedString::from(format!("{} · {}", props.date.get(), props.length.get()))))
                        )
                        .child(
                            progress_bar().label(copy::ER_PLAYED()).format("").size(Size::Small).value(Prop::bind(move || props.played.get().clamp(0.0, 1.0) * 100.0))
                                .variant(Prop::bind(move || match props.variant.get() { EpisodeRowVariant::Fill => ProgressBarVariant::Fill, EpisodeRowVariant::Cells => ProgressBarVariant::Cells }))
                        )
                )
                .child(
                    icon_button().glyph(IconGlyph::Download).label(copy::ER_DOWNLOAD()).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(EpisodeRowEvent::Download))
                )
                .child(
                    icon_button().glyph(IconGlyph::More).label(copy::ER_MORE()).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(EpisodeRowEvent::More))
                )
        })
    })
}
