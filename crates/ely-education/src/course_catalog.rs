//! 0932 CourseCatalog: every course on offer: a search over titles, topic chips that narrow the shelf, the count found, and the matching courses as cards that open their page. (compose 0ca0a536)

use ely_nsh_base::{BadgeVariant, CardGridVariant, Size, StackVariant, badge, card_grid, chip_select, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CourseCatalog`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CourseCatalogProps {
    /// The course titles.
    #[prop(default)]
    pub courses: Prop<Vec<SharedString>>,
    /// Each course's topic.
    #[prop(default)]
    pub topics: Prop<Vec<SharedString>>,
    /// Each course's level and length.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// A grid or masonry shelf.
    #[prop(default)]
    pub variant: Prop<CourseCatalogVariant>,
}

/// The looks of [`CourseCatalog`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CourseCatalogVariant {
    /// A grid.
    #[default]
    Grid,
    /// Masonry.
    Masonry,
}

/// What a [`CourseCatalog`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CourseCatalogEvent {
    /// A course was opened, by index in the full list.
    #[args(course)]
    Open(u32),
}

/// every course on offer: a search over titles, topic chips that narrow the shelf, the count found, and the matching courses as cards that open their page.
#[component]
pub fn CourseCatalog(props: CourseCatalogProps, cx: Scope<CourseCatalogEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(String::new());
            let picked = signal(Vec::<String>::new());
            let topics = move || { let mut t: Vec<SharedString> = Vec::new(); for x in props.topics.get() { if !t.contains(&x) { t.push(x) } } t };
            let found = move || props.courses.with(|c| props.topics.with(|t| (0..c.len()).filter(|i| {
                let q = query.with(|q| q.trim().to_lowercase());
                (q.is_empty() || c[*i].to_lowercase().contains(&q)) && picked.with(|p| p.is_empty() || t.get(*i).is_some_and(|x| p.iter().any(|s| s.as_str() == x.as_ref())))
            }).collect::<Vec<_>>()));
            let count = move || SharedString::from(copy::CT_FOUND().replace("{n}", &found().len().to_string()));
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::CT_SEARCH()).placeholder(copy::CT_PLACEHOLDER()).clear(copy::CT_CLEAR()).on_change(move |v: &String| query.set(v.clone())).on_clear(move || query.set(String::new()))
                )
                .child(
                    chip_select().label(copy::CT_TOPICS()).items(Prop::bind(topics)).size(Size::Small).on_change(move |v: &Vec<String>| picked.set(v.clone()))
                )
                .child(
                    badge().label(Prop::bind(count)).announce(Prop::bind(count)).variant(BadgeVariant::Outline)
                )
                .child(
                    card_grid().label(copy::CT_LABEL())
                        .titles(Prop::bind(move || { let keep = found(); props.courses.with(|c| keep.iter().map(|i| c[*i].clone()).collect::<Vec<_>>()) }))
                        .meta(Prop::bind(move || { let keep = found(); props.details.with(|d| keep.iter().filter_map(|i| d.get(*i).cloned()).collect::<Vec<_>>()) }))
                        .variant(Prop::bind(move || match props.variant.get() { CourseCatalogVariant::Grid => CardGridVariant::Grid, CourseCatalogVariant::Masonry => CardGridVariant::Masonry }))
                        .on_select(move |i: &u32| { if let Some(at) = found().get(*i as usize) { cx.emit(CourseCatalogEvent::Open(*at as u32)) } })
                )
        })
    })
}
