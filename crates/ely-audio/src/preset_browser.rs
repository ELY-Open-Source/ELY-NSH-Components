//! 1318 PresetBrowser: the sounds saved for an instrument: a search, chips to filter by category, the presets with their categories, and a key to load the one chosen. (compose 39f40aa2)

use ely_nsh_base::{ButtonVariant, ListVariant, Size, StackVariant, button, chip_select, list, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PresetBrowser`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PresetBrowserProps {
    /// The preset names.
    #[prop(default)]
    pub presets: Prop<Vec<SharedString>>,
    /// Each preset's category, an index into categories.
    #[prop(default)]
    pub kinds: Prop<Vec<u32>>,
    /// The category names.
    #[prop(default)]
    pub categories: Prop<Vec<SharedString>>,
    /// Rows or index list.
    #[prop(default)]
    pub variant: Prop<PresetBrowserVariant>,
}

/// The looks of [`PresetBrowser`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PresetBrowserVariant {
    /// Rows.
    #[default]
    Rows,
    /// A numbered list.
    Index,
}

/// What a [`PresetBrowser`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PresetBrowserEvent {
    /// A preset was loaded.
    #[args(preset)]
    Load(u32),
    /// The search changed.
    #[args(query)]
    Search(String),
}

/// the sounds saved for an instrument: a search, chips to filter by category, the presets with their categories, and a key to load the one chosen.
#[component]
pub fn PresetBrowser(props: PresetBrowserProps, cx: Scope<PresetBrowserEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(String::new());
            let picked = signal(Vec::<String>::new());
            let chosen = signal(None::<u32>);
            let shown = move || props.presets.with(|p| p.iter().enumerate().filter(|(i, n)| { let k = props.kinds.with(|k| k.get(*i).copied().unwrap_or(0)); let cat = props.categories.with(|c| c.get(k as usize).map(|c| c.to_string()).unwrap_or_default());
                n.to_lowercase().contains(&query.get().to_lowercase()) && (picked.with(|s| s.is_empty() || s.contains(&cat))) }).map(|(i, _)| i as u32).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::PB_SEARCH()).placeholder(copy::PB_SEARCH_HINT()).clear(copy::PB_CLEAR()).size(Size::Small).on_change(move |q: &String| { query.set(q.clone()); cx.emit(PresetBrowserEvent::Search(q.clone())) })
                )
                .child(
                    chip_select().label(copy::PB_CATEGORIES()).items(props.categories).size(Size::Small).on_change(move |v: &Vec<String>| picked.set(v.clone()))
                )
                .child(
                    list().label(copy::PB_LIST()).items(Prop::bind(move || shown().into_iter().map(|i| props.presets.with(|p| p[i as usize].clone())).collect::<Vec<_>>()))
                        .descriptions(Prop::bind(move || shown().into_iter().map(|i| props.categories.with(|c| c.get(props.kinds.with(|k| k.get(i as usize).copied().unwrap_or(0)) as usize).cloned().unwrap_or_default())).collect::<Vec<_>>()))
                        .empty(copy::PB_EMPTY()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { PresetBrowserVariant::Rows => ListVariant::Rows, PresetBrowserVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| chosen.set(shown().get(*i as usize).copied()))
                )
                .child(
                    button().label(copy::PB_LOAD()).variant(ButtonVariant::Primary).size(Size::Small).disabled(Prop::bind(move || chosen.get().is_none())).on_press(move || if let Some(i) = chosen.get() { cx.emit(PresetBrowserEvent::Load(i)) })
                )
        })
    })
}
