//! 1125 IntegrationsGallery: the apps a workspace can connect: a search, tabs by category with counts, and a grid of app cards marked connected or not. (compose 3f0af7ff)

use ely_nsh_base::{CardGridVariant, SegmentedNavVariant, Size, StackVariant, card_grid, search_field, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`IntegrationsGallery`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct IntegrationsGalleryProps {
    /// The apps.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// The categories.
    #[prop(default)]
    pub categories: Prop<Vec<SharedString>>,
    /// Each app's category.
    #[prop(default)]
    pub members: Prop<Vec<u32>>,
    /// The apps already connected.
    #[prop(default)]
    pub connected: Prop<Vec<u32>>,
    /// An even grid or masonry.
    #[prop(default)]
    pub variant: Prop<IntegrationsGalleryVariant>,
}

/// The looks of [`IntegrationsGallery`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IntegrationsGalleryVariant {
    /// An even grid.
    #[default]
    Grid,
    /// Masonry.
    Masonry,
}

/// What a [`IntegrationsGallery`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IntegrationsGalleryEvent {
    /// An app was opened.
    #[args(app)]
    Open(u32),
}

/// the apps a workspace can connect: a search, tabs by category with counts, and a grid of app cards marked connected or not.
#[component]
pub fn IntegrationsGallery(props: IntegrationsGalleryProps, cx: Scope<IntegrationsGalleryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let tab = signal(0u32);
            let query = signal(String::new());
            let keep = move || props.names.with(|n| props.members.with(|m| n.iter().enumerate().filter(|(i, x)| (tab.get() == 0 || m.get(*i).copied() == Some(tab.get() - 1)) && x.to_lowercase().contains(&query.get().to_lowercase())).map(|(i, _)| i).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::IG_FIND()).placeholder(copy::IG_FIND_HINT()).clear(copy::IG_CLEAR()).size(Size::Small).on_change(move |v: &String| query.set(v.clone()))
                )
                .child(
                    segmented_nav().label(copy::IG_TABS()).current(Prop::bind(move || tab.get())).variant(SegmentedNavVariant::Open).size(Size::Small).on_change(move |i: &u32| tab.set(*i))
                        .items(Prop::bind(move || { let mut v = vec![SharedString::from(copy::IG_ALL())]; v.extend(props.categories.get()); v }))
                        .counts(Prop::bind(move || { let m = props.members.get(); let mut v = vec![SharedString::from(m.len().to_string())]; v.extend(props.categories.with(|c| (0..c.len()).map(|i| SharedString::from(m.iter().filter(|x| **x as usize == i).count().to_string())).collect::<Vec<_>>())); v }))
                )
                .child(
                    card_grid().label(copy::IG_LABEL())
                        .titles(Prop::bind(move || props.names.with(|n| keep().into_iter().map(|i| n[i].clone()).collect::<Vec<_>>())))
                        .meta(Prop::bind(move || props.connected.with(|c| keep().into_iter().map(|i| SharedString::from(if c.contains(&(i as u32)) { copy::IG_ON() } else { copy::IG_OFF() })).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { IntegrationsGalleryVariant::Grid => CardGridVariant::Grid, IntegrationsGalleryVariant::Masonry => CardGridVariant::Masonry }))
                        .on_select(move |i: &u32| { if let Some(at) = keep().get(*i as usize) { cx.emit(IntegrationsGalleryEvent::Open(*at as u32)) } })
                )
        })
    })
}
