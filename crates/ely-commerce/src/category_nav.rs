//! 0614 CategoryNav: the category tree walked down a level at a time: the path so far as breadcrumbs, the level's categories as a list, a leaf opening its aisle. (compose bb3b4726)

use ely_nsh_base::{BreadcrumbVariant, StackVariant, breadcrumb, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CategoryNav`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CategoryNavProps {
    /// Every category's name.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each category's parent, counted from one; zero is the top.
    #[prop(default)]
    pub parents: Prop<Vec<u32>>,
    /// Slash or arrow breadcrumbs.
    #[prop(default)]
    pub variant: Prop<CategoryNavVariant>,
}

/// The looks of [`CategoryNav`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CategoryNavVariant {
    /// Slash breadcrumbs.
    #[default]
    Slash,
    /// Arrow breadcrumbs.
    Arrow,
}

/// What a [`CategoryNav`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CategoryNavEvent {
    /// A leaf category was opened.
    #[args(category)]
    Open(u32),
}

/// the category tree walked down a level at a time: the path so far as breadcrumbs, the level's categories as a list, a leaf opening its aisle.
#[component]
pub fn CategoryNav(props: CategoryNavProps, cx: Scope<CategoryNavEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let path = signal(Vec::<u32>::new());
            let here = move || path.with(|p| p.last().copied().unwrap_or(0));
            let below = move |of: u32| props.parents.with(|p| p.iter().enumerate().filter(|(_, x)| **x == of).map(|(i, _)| i as u32 + 1).collect::<Vec<_>>());
            let name = move |id: u32| props.names.with(|n| n.get(id.saturating_sub(1) as usize).cloned().unwrap_or_default());
            stack().variant(StackVariant::Column)
                .child(
                    breadcrumb().label(copy::CN_PATH()).expand(copy::CN_EXPAND())
                        .items(Prop::bind(move || std::iter::once(SharedString::from(copy::CN_ALL())).chain(path.get().into_iter().map(name)).collect::<Vec<_>>()))
                        .variant(Prop::bind(move || match props.variant.get() { CategoryNavVariant::Slash => BreadcrumbVariant::Slash, CategoryNavVariant::Arrow => BreadcrumbVariant::Arrow }))
                        .on_navigate(move |i: &u32| path.update(|p| p.truncate(*i as usize)))
                )
                .child(
                    list().label(copy::CN_LIST()).empty(copy::CN_EMPTY())
                        .items(Prop::bind(move || below(here()).into_iter().map(name).collect::<Vec<_>>()))
                        .descriptions(Prop::bind(move || below(here()).into_iter().map(|id| SharedString::from(match below(id).len() { 0 => copy::CN_LEAF().to_string(), n => copy::CN_MORE().replace("{n}", &n.to_string()) })).collect::<Vec<_>>()))
                        .on_select(move |i: &u32| if let Some(&id) = below(here()).get(*i as usize) {
                        if below(id).is_empty() { cx.emit(CategoryNavEvent::Open(id - 1)) } else { path.update(|p| p.push(id)) }
                        })
                )
        })
    })
}
