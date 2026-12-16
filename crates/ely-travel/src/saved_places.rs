//! 1815 SavedPlaces: the places the user saved: views for all, home and work, favourites and want to go with their counts, the places in the view, and a key to add one. (compose cd2e5442)

use ely_nsh_base::{IconButtonVariant, IconGlyph, ListVariant, PanelVariant, SegmentedNavVariant, icon_button, list, panel, segmented_nav};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SavedPlaces`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SavedPlacesProps {
    /// The places in the view.
    #[prop(default)]
    pub places: Prop<Vec<SharedString>>,
    /// Each place's address.
    #[prop(default)]
    pub addresses: Prop<Vec<SharedString>>,
    /// The count in each view, as shown.
    #[prop(default)]
    pub counts: Prop<Vec<SharedString>>,
    /// The view shown.
    #[prop(default)]
    pub current: Prop<u32>,
    /// Rows or an index.
    #[prop(default)]
    pub variant: Prop<SavedPlacesVariant>,
}

/// The looks of [`SavedPlaces`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SavedPlacesVariant {
    /// Rows.
    #[default]
    Rows,
    /// An index.
    Index,
}

/// What a [`SavedPlaces`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SavedPlacesEvent {
    /// Another view was picked.
    #[args(view)]
    View(u32),
    /// A place was picked.
    #[args(place)]
    Open(u32),
    /// Add was pressed.
    Add,
}

/// the places the user saved: views for all, home and work, favourites and want to go with their counts, the places in the view, and a key to add one.
#[component]
pub fn SavedPlaces(props: SavedPlacesProps, cx: Scope<SavedPlacesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::SP_TITLE()).variant(PanelVariant::Inset)
                .child(
                    segmented_nav().label(copy::SP_VIEWS()).items(split(copy::SP_LISTS())).counts(props.counts).current(props.current).variant(SegmentedNavVariant::Open)
                        .on_change(move |i: &u32| cx.emit(SavedPlacesEvent::View(*i)))
                )
                .child(
                    list().label(copy::SP_PLACES()).items(props.places).descriptions(props.addresses).empty(copy::SP_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { SavedPlacesVariant::Rows => ListVariant::Rows, SavedPlacesVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| cx.emit(SavedPlacesEvent::Open(*i)))
                )
                .child(
                    icon_button().glyph(IconGlyph::Plus).label(copy::SP_ADD()).variant(IconButtonVariant::Floating).on_press(move || cx.emit(SavedPlacesEvent::Add))
                )
        })
    })
}
