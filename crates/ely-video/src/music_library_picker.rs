//! 1442 MusicLibraryPicker: picking music for the edit: mood chips, the tracks with their length, and a key to lay the chosen track in. (compose dd463052)

use ely_nsh_base::{ButtonVariant, ChipSelectVariant, PlaylistVariant, Size, StackVariant, button, chip_select, playlist, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MusicLibraryPicker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MusicLibraryPickerProps {
    /// The moods to filter by.
    #[prop(default)]
    pub moods: Prop<Vec<SharedString>>,
    /// The tracks.
    #[prop(default)]
    pub tracks: Prop<Vec<SharedString>>,
    /// Each track's length as minutes:seconds.
    #[prop(default)]
    pub lengths: Prop<Vec<SharedString>>,
    /// Ruled or block rows.
    #[prop(default)]
    pub variant: Prop<MusicLibraryPickerVariant>,
}

/// The looks of [`MusicLibraryPicker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MusicLibraryPickerVariant {
    /// Ruled rows.
    #[default]
    Ruled,
    /// Block rows.
    Blocks,
}

/// What a [`MusicLibraryPicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MusicLibraryPickerEvent {
    /// The moods changed.
    #[args(moods)]
    Mood(Vec<String>),
    /// A track was chosen.
    #[args(track)]
    Select(u32),
    /// The chosen track was laid in.
    #[args(track)]
    Use(u32),
}

/// picking music for the edit: mood chips, the tracks with their length, and a key to lay the chosen track in.
#[component]
pub fn MusicLibraryPicker(props: MusicLibraryPickerProps, cx: Scope<MusicLibraryPickerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let chosen = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    chip_select().label(copy::MU_MOODS()).items(props.moods).variant(ChipSelectVariant::Accent).size(Size::Small).on_change(move |v: &Vec<String>| cx.emit(MusicLibraryPickerEvent::Mood(v.clone())))
                )
                .child(
                    playlist().label(copy::MU_LIST()).tracks(props.tracks).durations(props.lengths).value(Prop::bind(move || chosen.get())).count(copy::MU_COUNT()).current_label(copy::MU_CURRENT())
                        .variant(Prop::bind(move || match props.variant.get() { MusicLibraryPickerVariant::Ruled => PlaylistVariant::Ruled, MusicLibraryPickerVariant::Blocks => PlaylistVariant::Blocks }))
                        .on_select(move |i: &u32| { chosen.set(*i); cx.emit(MusicLibraryPickerEvent::Select(*i)) })
                )
                .child(
                    button().label(copy::MU_USE()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(MusicLibraryPickerEvent::Use(chosen.get())))
                )
        })
    })
}
