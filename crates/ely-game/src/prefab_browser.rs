//! 2172 PrefabBrowser: the prefabs on disk: the folder's path, its folders and prefabs as a list or grid, and a search to narrow them. (compose d6285785)

use ely_nsh_base::{FileBrowserVariant, Size, StackVariant, file_browser, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PrefabBrowser`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PrefabBrowserProps {
    /// The folders down to the one shown.
    #[prop(default)]
    pub path: Prop<Vec<SharedString>>,
    /// The folders in it.
    #[prop(default)]
    pub folders: Prop<Vec<SharedString>>,
    /// The prefabs: name, size in bytes, when it changed, kind.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// A list or grid.
    #[prop(default)]
    pub variant: Prop<PrefabBrowserVariant>,
}

/// The looks of [`PrefabBrowser`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PrefabBrowserVariant {
    /// A list.
    #[default]
    List,
    /// A grid.
    Grid,
}

/// What a [`PrefabBrowser`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PrefabBrowserEvent {
    /// A prefab was opened.
    #[args(prefab)]
    Open(u32),
    /// A folder was entered.
    #[args(folder)]
    Enter(u32),
    /// A search was run.
    #[args(query)]
    Search(String),
}

/// the prefabs on disk: the folder's path, its folders and prefabs as a list or grid, and a search to narrow them.
#[component]
pub fn PrefabBrowser(props: PrefabBrowserProps, cx: Scope<PrefabBrowserEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::PB_SEARCH()).placeholder(copy::PB_HINT()).clear(copy::PB_CLEAR()).size(Size::Small).on_submit(move |v: &String| cx.emit(PrefabBrowserEvent::Search(v.clone())))
                )
                .child(
                    file_browser().label(copy::PB_TITLE()).path(props.path).folders(props.folders).rows(props.rows).labels(ely_nsh_base::copy::parts_n(copy::PB_WORDS(), 6).into_iter().map(SharedString::from).collect::<Vec<_>>())
                        .variant(Prop::bind(move || match props.variant.get() { PrefabBrowserVariant::List => FileBrowserVariant::List, PrefabBrowserVariant::Grid => FileBrowserVariant::Grid }))
                        .on_open(move |i: &u32| cx.emit(PrefabBrowserEvent::Open(*i))).on_enter(move |i: &u32| cx.emit(PrefabBrowserEvent::Enter(*i)))
                )
        })
    })
}
