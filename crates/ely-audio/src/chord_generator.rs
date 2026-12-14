//! 1326 ChordGenerator: chords to play with one finger: the song key, a voicing choice, the chord pads, and the notes of the chord played last. (compose 39f40aa2)

use ely_nsh_base::{ChordPadVariant, Size, StackVariant, TextVariant, chord_pad, dropdown_menu, segmented_control, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChordGenerator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChordGeneratorProps {
    /// The song keys.
    #[prop(default)]
    pub keys: Prop<Vec<SharedString>>,
    /// The key in use.
    #[prop(default)]
    pub key: Prop<u32>,
    /// The chord symbols, four to a row.
    #[prop(default)]
    pub chords: Prop<Vec<SharedString>>,
    /// Each chord's notes, as shown.
    #[prop(default)]
    pub notes: Prop<Vec<SharedString>>,
    /// Rubber or ink pads.
    #[prop(default)]
    pub variant: Prop<ChordGeneratorVariant>,
}

/// The looks of [`ChordGenerator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChordGeneratorVariant {
    /// Rubber pads.
    #[default]
    Rubber,
    /// Ink pads.
    Ink,
}

/// What a [`ChordGenerator`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChordGeneratorEvent {
    /// Another key was chosen.
    #[args(key)]
    Key(u32),
    /// The voicing changed: 0 close, 1 open, 2 drop 2.
    #[args(voicing)]
    Voicing(u32),
    /// A chord was played.
    #[args(chord)]
    Play(u32),
}

/// chords to play with one finger: the song key, a voicing choice, the chord pads, and the notes of the chord played last.
#[component]
pub fn ChordGenerator(props: ChordGeneratorProps, cx: Scope<ChordGeneratorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let last = signal(None::<u32>);
            let played = move || last.get().and_then(|i| props.notes.with(|n| n.get(i as usize).cloned())).unwrap_or_else(|| SharedString::from(copy::CH_NONE()));
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            dropdown_menu().label(copy::CH_KEY()).trigger(copy::CH_PICK()).checked(copy::CH_CHECKED()).items(props.keys).value(props.key).size(Size::Small).on_change(move |i: &u32| cx.emit(ChordGeneratorEvent::Key(*i)))
                        )
                        .child(
                            segmented_control().label(copy::CH_VOICING()).items(split(copy::CH_VOICINGS())).size(Size::Small).on_change(move |i: &u32| cx.emit(ChordGeneratorEvent::Voicing(*i)))
                        )
                )
                .child(
                    chord_pad().label(copy::CH_PADS()).chords(props.chords).value(Prop::bind(move || props.keys.with(|k| k.get(props.key.get() as usize).cloned().unwrap_or_default()))).labels(split(copy::CH_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ChordGeneratorVariant::Rubber => ChordPadVariant::Rubber, ChordGeneratorVariant::Ink => ChordPadVariant::Ink }))
                        .on_play(move |i: &u32| { last.set(Some(*i)); cx.emit(ChordGeneratorEvent::Play(*i)) })
                )
                .child(
                    text().variant(TextVariant::Body).text(Prop::bind(played))
                )
        })
    })
}
