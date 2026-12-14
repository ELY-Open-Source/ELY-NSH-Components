//! 2136 ServerBrowser: finding a server: a search, filters such as not full and low ping, the servers with map, players and ping, and keys to refresh and join. (compose d6285785)

use ely_nsh_base::{ButtonVariant, DataTableVariant, IconButtonVariant, IconGlyph, Size, StackVariant, button, chip_select, data_table, icon_button, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ServerBrowser`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ServerBrowserProps {
    /// Each server: name, map, players, ping.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Striped or ledger rows.
    #[prop(default)]
    pub variant: Prop<ServerBrowserVariant>,
}

/// The looks of [`ServerBrowser`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ServerBrowserVariant {
    /// Striped.
    #[default]
    Striped,
    /// A ledger.
    Ledger,
}

/// What a [`ServerBrowser`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ServerBrowserEvent {
    /// A server was joined.
    #[args(server)]
    Join(u32),
    /// Refresh was pressed.
    Refresh,
    /// The filters changed.
    #[args(filters)]
    Filter(Vec<String>),
}

/// finding a server: a search, filters such as not full and low ping, the servers with map, players and ping, and keys to refresh and join.
#[component]
pub fn ServerBrowser(props: ServerBrowserProps, cx: Scope<ServerBrowserEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let query = signal(String::new());
            let at = signal(u32::MAX);
            let shown = move || props.rows.with(|r| r.iter().filter(|row| query.with(|q| q.is_empty() || row.first().is_some_and(|n| n.to_lowercase().contains(&q.to_lowercase())))).cloned().collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            search_field().label(copy::SV_SEARCH()).placeholder(copy::SV_HINT()).clear(copy::SV_CLEAR()).size(Size::Small).on_change(move |v: &String| query.set(v.clone()))
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Turn).label(copy::SV_REFRESH()).variant(IconButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(ServerBrowserEvent::Refresh))
                        )
                )
                .child(
                    chip_select().label(copy::SV_FILTERS()).items(split(copy::SV_FILTER_NAMES())).size(Size::Small).on_change(move |v: &Vec<String>| cx.emit(ServerBrowserEvent::Filter(v.clone())))
                )
                .child(
                    data_table().label(copy::SV_TITLE()).columns(split(copy::SV_COLUMNS())).rows(Prop::bind(shown)).empty(copy::SV_EMPTY()).sort(copy::SV_SORT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ServerBrowserVariant::Striped => DataTableVariant::Striped, ServerBrowserVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| at.set(*i))
                )
                .child(
                    button().label(copy::SV_JOIN()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || at.get() == u32::MAX)).on_press(move || cx.emit(ServerBrowserEvent::Join(at.get_untracked())))
                )
        })
    })
}
