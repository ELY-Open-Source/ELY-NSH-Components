//! 2183 ModBrowser: mods made by players: a search, the sort, the mods as cards with author and downloads, and a key to subscribe to the chosen one. (compose d6285785)

use ely_nsh_base::{ButtonVariant, CardGridVariant, DropdownMenuVariant, Size, StackVariant, button, card_grid, dropdown_menu, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ModBrowser`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ModBrowserProps {
    /// The mods.
    #[prop(default)]
    pub mods: Prop<Vec<SharedString>>,
    /// Each mod's author and downloads.
    #[prop(default)]
    pub meta: Prop<Vec<SharedString>>,
    /// A grid or masonry.
    #[prop(default)]
    pub variant: Prop<ModBrowserVariant>,
}

/// The looks of [`ModBrowser`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ModBrowserVariant {
    /// A grid.
    #[default]
    Grid,
    /// Masonry.
    Masonry,
}

/// What a [`ModBrowser`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ModBrowserEvent {
    /// A mod was subscribed to.
    #[args(item)]
    Subscribe(u32),
    /// The sort changed.
    #[args(order)]
    Sort(u32),
    /// A search was run.
    #[args(query)]
    Search(String),
}

/// mods made by players: a search, the sort, the mods as cards with author and downloads, and a key to subscribe to the chosen one.
#[component]
pub fn ModBrowser(props: ModBrowserProps, cx: Scope<ModBrowserEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(u32::MAX);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            search_field().label(copy::MB_SEARCH()).placeholder(copy::MB_HINT()).clear(copy::MB_CLEAR()).size(Size::Small).on_submit(move |v: &String| cx.emit(ModBrowserEvent::Search(v.clone())))
                        )
                        .child(
                            dropdown_menu().label(copy::MB_SORT()).trigger(copy::MB_SORT()).items(split(copy::MB_ORDERS())).checked(copy::MB_CHECKED()).variant(DropdownMenuVariant::Quiet)
                                .on_change(move |i: &u32| cx.emit(ModBrowserEvent::Sort(*i)))
                        )
                )
                .child(
                    card_grid().label(copy::MB_TITLE()).titles(props.mods).meta(props.meta)
                        .variant(Prop::bind(move || match props.variant.get() { ModBrowserVariant::Grid => CardGridVariant::Grid, ModBrowserVariant::Masonry => CardGridVariant::Masonry }))
                        .on_select(move |i: &u32| at.set(*i))
                )
                .child(
                    button().variant(ButtonVariant::Primary).disabled(Prop::bind(move || at.get() == u32::MAX))
                        .label(Prop::bind(move || SharedString::from(match props.mods.with(|m| m.get(at.get() as usize).cloned()) { Some(m) => copy::MB_SUBSCRIBE().replace("{name}", &m), None => copy::MB_PICK().to_string() })))
                        .on_press(move || cx.emit(ModBrowserEvent::Subscribe(at.get_untracked())))
                )
        })
    })
}
