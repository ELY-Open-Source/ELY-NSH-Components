//! 1970 AudioArticle: a story read aloud: the narrator and length over a waveform deck, and the reading speed. (compose 91068e5b)

use ely_nsh_base::{AudioPlayerVariant, CaptionVariant, IconGlyph, IconVariant, SegmentedControlVariant, Size, StackVariant, audio_player, caption, icon, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AudioArticle`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AudioArticleProps {
    /// The recording.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The story.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Who reads it.
    #[prop(default)]
    pub narrator: Prop<SharedString>,
    /// How long it runs.
    #[prop(default)]
    pub length: Prop<SharedString>,
    /// The waveform, 0 to 1.
    #[prop(default)]
    pub peaks: Prop<Vec<f64>>,
    /// A deck or a strip.
    #[prop(default)]
    pub variant: Prop<AudioArticleVariant>,
}

/// The looks of [`AudioArticle`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AudioArticleVariant {
    /// A deck.
    #[default]
    Deck,
    /// A strip.
    Strip,
}

/// What a [`AudioArticle`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AudioArticleEvent {
    /// Playback started or stopped.
    #[args(playing)]
    Play(bool),
    /// The speed changed.
    #[args(speed)]
    Speed(u32),
}

/// a story read aloud: the narrator and length over a waveform deck, and the reading speed.
#[component]
pub fn AudioArticle(props: AudioArticleProps, cx: Scope<AudioArticleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let speed = signal(1u32);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            icon().glyph(IconGlyph::Volume).variant(IconVariant::Muted).size(Size::Small)
                        )
                        .child(
                            caption().text(Prop::bind(move || SharedString::from(copy::AA_READ_BY().replace("{name}", &props.narrator.get()).replace("{time}", &props.length.get())))).variant(CaptionVariant::Note)
                        )
                )
                .child(
                    audio_player().src(props.src).title(props.title).source(props.narrator).peaks(props.peaks).labels(split(copy::AA_KEYS()))
                        .variant(Prop::bind(move || match props.variant.get() { AudioArticleVariant::Deck => AudioPlayerVariant::Deck, AudioArticleVariant::Strip => AudioPlayerVariant::Strip }))
                        .on_play(move |v: &bool| cx.emit(AudioArticleEvent::Play(*v)))
                )
                .child(
                    segmented_control().label(copy::AA_SPEED()).items(split(copy::AA_SPEEDS())).value(Prop::bind(move || speed.get())).variant(SegmentedControlVariant::Outline).size(Size::Small)
                        .on_change(move |i: &u32| { speed.set(*i); cx.emit(AudioArticleEvent::Speed(*i)) })
                )
        })
    })
}
