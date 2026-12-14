//! 2182 LocalizationTable: the game's text in every language: each key's line per language in a table edited in place, the languages to show, and how many lines are still missing. (compose d6285785)

use ely_nsh_base::{BadgeVariant, EditableTableEvent, EditableTableVariant, HeadingVariant, Size, StackVariant, badge, chip_select, editable_table, heading, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LocalizationTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LocalizationTableProps {
    /// The languages.
    #[prop(default)]
    pub languages: Prop<Vec<SharedString>>,
    /// Each key: the key, then its line per language; empty is missing.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// A grid or sheet.
    #[prop(default)]
    pub variant: Prop<LocalizationTableVariant>,
}

/// The looks of [`LocalizationTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LocalizationTableVariant {
    /// A grid.
    #[default]
    Grid,
    /// A sheet.
    Sheet,
}

/// What a [`LocalizationTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LocalizationTableEvent {
    /// A line was changed.
    #[args(row, column, text)]
    Edit(u32, u32, String),
    /// The languages shown changed.
    #[args(languages)]
    Show(Vec<String>),
}

/// the game's text in every language: each key's line per language in a table edited in place, the languages to show, and how many lines are still missing.
#[component]
pub fn LocalizationTable(props: LocalizationTableProps, cx: Scope<LocalizationTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let missing = move || props.rows.with(|r| r.iter().map(|row| row.iter().skip(1).filter(|c| c.is_empty()).count()).sum::<usize>());
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(copy::LZ_TITLE()).variant(HeadingVariant::Section)
                        )
                        .child(
                            badge().label(Prop::bind(move || SharedString::from(missing().to_string()))).announce(copy::LZ_MISSING()).size(Size::Small)
                                .variant(Prop::bind(move || if missing() > 0 { BadgeVariant::Accent } else { BadgeVariant::Outline }))
                        )
                )
                .child(
                    chip_select().label(copy::LZ_SHOW()).items(props.languages).value(props.languages).size(Size::Small).on_change(move |v: &Vec<String>| cx.emit(LocalizationTableEvent::Show(v.clone())))
                )
                .child(
                    editable_table().label(copy::LZ_TITLE()).rows(props.rows).edit(copy::LZ_EDIT()).invalid(copy::LZ_INVALID())
                        .columns(Prop::bind(move || std::iter::once(SharedString::from(copy::LZ_KEY())).chain(props.languages.get()).collect::<Vec<_>>()))
                        .variant(Prop::bind(move || match props.variant.get() { LocalizationTableVariant::Grid => EditableTableVariant::Grid, LocalizationTableVariant::Sheet => EditableTableVariant::Sheet }))
                        .on_change(move |e: &EditableTableEvent| { let EditableTableEvent::Change(r, c, v) = e; cx.emit(LocalizationTableEvent::Edit(*r, *c, v.clone())) })
                )
        })
    })
}
