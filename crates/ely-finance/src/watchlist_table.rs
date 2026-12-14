//! 0362 WatchlistTable: watched instruments in a sortable table with a filter field; a press opens the instrument, the add key asks for another. (compose b5d59089)

use ely_nsh_base::{DataTableVariant, IconGlyph, Size, StackVariant, data_table, icon_button, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WatchlistTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WatchlistTableProps {
    /// Symbol, last, change and volume per instrument.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Outline or striped rows.
    #[prop(default)]
    pub variant: Prop<WatchlistTableVariant>,
    /// The row height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`WatchlistTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WatchlistTableVariant {
    /// Outlined rows.
    #[default]
    Outline,
    /// Striped rows.
    Striped,
}

/// What a [`WatchlistTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WatchlistTableEvent {
    /// A row was opened.
    #[args(index)]
    Select(u32),
    /// The add key was pressed.
    Add,
}

/// watched instruments in a sortable table with a filter field; a press opens the instrument, the add key asks for another.
#[component]
pub fn WatchlistTable(props: WatchlistTableProps, cx: Scope<WatchlistTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(SharedString::default());
            let columns: Vec<SharedString> = [copy::WL_SYMBOL(), copy::WL_LAST(), copy::WL_CHANGE(), copy::WL_VOLUME()].map(SharedString::from).to_vec();
            let shown = move || {
                let q = query.get().to_lowercase();
                props.rows.with(|rows| rows.iter().filter(|r| r.first().is_some_and(|s| s.to_lowercase().contains(&q))).cloned().collect::<Vec<_>>())
            };
            let open = move |i: &u32| {
                let symbol = shown().get(*i as usize).and_then(|r| r.first().cloned()).unwrap_or_default();
                let at = props.rows.with_untracked(|rows| rows.iter().position(|r| r.first() == Some(&symbol)).unwrap_or_default());
                cx.emit(WatchlistTableEvent::Select(at as u32));
            };
            stack().variant(StackVariant::Column).size(props.size)
                .child(
                    stack().variant(StackVariant::Row).size(props.size)
                        .child(
                            search_field().label(copy::WL_FILTER()).placeholder(copy::WL_PLACEHOLDER()).clear(copy::WL_CLEAR()).size(props.size)
                                .on_change(move |q: &String| query.set(q.clone().into()))
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Plus).label(copy::WL_ADD()).size(props.size).on_press(move || cx.emit(WatchlistTableEvent::Add))
                        )
                )
                .child(
                    data_table().label(copy::WL_TITLE()).columns(columns).rows(Prop::bind(shown)).empty(copy::WL_EMPTY()).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { WatchlistTableVariant::Outline => DataTableVariant::Outline, WatchlistTableVariant::Striped => DataTableVariant::Striped }))
                        .on_select(open)
                )
        })
    })
}
