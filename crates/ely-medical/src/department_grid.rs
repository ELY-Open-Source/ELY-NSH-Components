//! 0838 DepartmentGrid: a hospital's departments as a grid of tiles with where each is, a filter field that narrows the tiles, and a tile opening its department. (compose 7c58d73b)

use ely_nsh_base::{CardGridVariant, HeadingVariant, SearchFieldVariant, StackVariant, card_grid, heading, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DepartmentGrid`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DepartmentGridProps {
    /// The departments.
    #[prop(default)]
    pub departments: Prop<Vec<SharedString>>,
    /// Where each is: building and floor.
    #[prop(default)]
    pub places: Prop<Vec<SharedString>>,
    /// A grid or masonry.
    #[prop(default)]
    pub variant: Prop<DepartmentGridVariant>,
}

/// The looks of [`DepartmentGrid`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DepartmentGridVariant {
    /// A grid.
    #[default]
    Grid,
    /// Masonry.
    Masonry,
}

/// What a [`DepartmentGrid`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DepartmentGridEvent {
    /// A department was opened, by index in the full list.
    #[args(department)]
    Open(u32),
}

/// a hospital's departments as a grid of tiles with where each is, a filter field that narrows the tiles, and a tile opening its department.
#[component]
pub fn DepartmentGrid(props: DepartmentGridProps, cx: Scope<DepartmentGridEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(String::new());
            let keep = move || props.departments.with(|d| (0..d.len()).filter(|i| { let q = query.with(|q| q.trim().to_lowercase()); q.is_empty() || d[*i].to_lowercase().contains(&q) }).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::DG_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    search_field().label(copy::DG_FILTER()).placeholder(copy::DG_PLACEHOLDER()).clear(copy::DG_CLEAR()).variant(SearchFieldVariant::Quiet).on_change(move |v: &String| query.set(v.clone())).on_clear(move || query.set(String::new()))
                )
                .child(
                    card_grid().label(copy::DG_LABEL())
                        .titles(Prop::bind(move || { let k = keep(); props.departments.with(|d| k.iter().map(|i| d[*i].clone()).collect::<Vec<_>>()) }))
                        .meta(Prop::bind(move || { let k = keep(); props.places.with(|p| k.iter().map(|i| p.get(*i).cloned().unwrap_or_default()).collect::<Vec<_>>()) }))
                        .variant(Prop::bind(move || match props.variant.get() { DepartmentGridVariant::Grid => CardGridVariant::Grid, DepartmentGridVariant::Masonry => CardGridVariant::Masonry }))
                        .on_select(move |i: &u32| { if let Some(at) = keep().get(*i as usize) { cx.emit(DepartmentGridEvent::Open(*at as u32)) } })
                )
        })
    })
}
