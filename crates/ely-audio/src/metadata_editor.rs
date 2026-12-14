//! 1383 MetadataEditor: a track's tags as a form: title, artist, album, ISRC code, the genre, and a key to save them. (compose 39f40aa2)

use ely_nsh_base::{FormVariant, Size, form, segmented_control, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MetadataEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MetadataEditorProps {
    /// The title, artist, album and ISRC.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// The genres.
    #[prop(default)]
    pub genres: Prop<Vec<SharedString>>,
    /// The genre set.
    #[prop(default)]
    pub genre: Prop<u32>,
    /// The last save failed.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Sheet or bare form.
    #[prop(default)]
    pub variant: Prop<MetadataEditorVariant>,
}

/// The looks of [`MetadataEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MetadataEditorVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// No frame.
    Bare,
}

/// What a [`MetadataEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MetadataEditorEvent {
    /// Save was pressed.
    #[args(values, genre)]
    Save(Vec<String>, u32),
}

/// a track's tags as a form: title, artist, album, ISRC code, the genre, and a key to save them.
#[component]
pub fn MetadataEditor(props: MetadataEditorProps, cx: Scope<MetadataEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let fields = signal(props.values.get_untracked().iter().map(|s| s.to_string()).collect::<Vec<_>>());
            effect(move || fields.set(props.values.get().iter().map(|s| s.to_string()).collect::<Vec<_>>()));
            let genre = signal(props.genre.get_untracked());
            effect(move || genre.set(props.genre.get()));
            let edit = move |i: usize, v: String| fields.update(|f| { if f.len() <= i { f.resize(i + 1, String::new()) } f[i] = v });
            let start = move |i: usize| props.values.with(|v| v.get(i).cloned().unwrap_or_default());
            form().title(copy::MD_TITLE()).submit(copy::MD_SAVE()).message(Prop::bind(move || SharedString::from(if props.invalid.get() { copy::MD_FAILED() } else { copy::MD_NOTE() }))).invalid(props.invalid)
                .variant(Prop::bind(move || match props.variant.get() { MetadataEditorVariant::Sheet => FormVariant::Sheet, MetadataEditorVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(MetadataEditorEvent::Save(fields.get(), genre.get())))
                .child(
                    text_field().label(copy::MD_TRACK()).value(Prop::bind(move || start(0))).size(Size::Small).on_change(move |v: &String| edit(0, v.clone()))
                )
                .child(
                    text_field().label(copy::MD_ARTIST()).value(Prop::bind(move || start(1))).size(Size::Small).on_change(move |v: &String| edit(1, v.clone()))
                )
                .child(
                    text_field().label(copy::MD_ALBUM()).value(Prop::bind(move || start(2))).size(Size::Small).on_change(move |v: &String| edit(2, v.clone()))
                )
                .child(
                    text_field().label(copy::MD_ISRC()).value(Prop::bind(move || start(3))).size(Size::Small).on_change(move |v: &String| edit(3, v.clone()))
                )
                .child(
                    segmented_control().label(copy::MD_GENRE()).items(props.genres).value(Prop::bind(move || genre.get())).size(Size::Small).on_change(move |i: &u32| genre.set(*i))
                )
        })
    })
}
