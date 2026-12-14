//! 1437 DuplicateFinder: clips found twice: each group of copies in an outline with size and place, and keys to keep the newest or remove the rest. (compose dd463052)

use ely_nsh_base::{Size, StackVariant, TextVariant, TreeTableVariant, button_group, stack, text, tree_table};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DuplicateFinder`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DuplicateFinderProps {
    /// The rows: file, size, place; a group's first row heads it.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Each row's depth: 0 a group, 1 a copy.
    #[prop(default)]
    pub depths: Prop<Vec<u32>>,
    /// Table or outline rows.
    #[prop(default)]
    pub variant: Prop<DuplicateFinderVariant>,
}

/// The looks of [`DuplicateFinder`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DuplicateFinderVariant {
    /// A table.
    #[default]
    Table,
    /// An outline.
    Outline,
}

/// What a [`DuplicateFinder`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DuplicateFinderEvent {
    /// A row was chosen.
    #[args(row)]
    Select(u32),
    /// A key was pressed: 0 keep the newest, 1 remove the copies.
    #[args(action)]
    Resolve(u32),
}

/// clips found twice: each group of copies in an outline with size and place, and keys to keep the newest or remove the rest.
#[component]
pub fn DuplicateFinder(props: DuplicateFinderProps, cx: Scope<DuplicateFinderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let groups = move || SharedString::from(copy::DF_COUNT().replace("{n}", &props.depths.with(|d| d.iter().filter(|x| **x == 0).count()).to_string()));
            stack().variant(StackVariant::Column)
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(groups))
                )
                .child(
                    tree_table().label(copy::DF_TABLE()).columns(split(copy::DF_COLUMNS())).rows(props.rows).depths(props.depths)
                        .variant(Prop::bind(move || match props.variant.get() { DuplicateFinderVariant::Table => TreeTableVariant::Table, DuplicateFinderVariant::Outline => TreeTableVariant::Outline }))
                        .on_select(move |i: &u32| cx.emit(DuplicateFinderEvent::Select(*i)))
                )
                .child(
                    button_group().label(copy::DF_ACTIONS()).items(split(copy::DF_KEYS())).size(Size::Small).on_press(move |k: &u32| cx.emit(DuplicateFinderEvent::Resolve(*k)))
                )
        })
    })
}
