//! DataTable: NSH's virtualized table in the house look: mono cells, hairline rules, uppercase titles; VirtualTable is its alias and EditableTable its editable look.

use nsh_base::{
    DataTableApi, DataTableClasses, DataTableColumn, DataTablePress, DataTableRange, DataTableRows,
    DataTableSelection, DataTableSort,
};

use nsh_core::{element::is_desktop, keymap::When, prelude::*};

use super::{
    text_field::text_field,
    tokens::{SPACE_SMALL, Size},
};
use crate::{alias, copy};

/// The look of a [`DataTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DataTableVariant {
    /// Cells show their text.
    #[default]
    Default,
    /// The selected cell edits in a field under the table; Return reports the new text (EditableTable).
    Editable,
}

/// The props of [`DataTable`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DataTableProps {
    /// The columns, left to right; fixed ones lead.
    #[prop(default)]
    pub columns: Prop<Vec<DataTableColumn>>,
    /// The rows held, from `dataStart` on: objects keyed by the columns, or arrays.
    #[prop(default)]
    pub data: Prop<DataTableRows>,
    /// All rows, when the app holds only some in `data`.
    pub row_count: Prop<Option<u32>>,
    /// The row the first of `data` is.
    #[prop(default)]
    pub data_start: Prop<u32>,
    /// What the rows are sorted by; the app sorts.
    pub sort: Prop<Option<DataTableSort>>,
    /// What screen readers call the table.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<DataTableVariant>,
    /// Row height and type: small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of a [`DataTable`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DataTableEvent {
    /// The rows in view changed: fetch the rows around them.
    #[args(range)]
    VisibleRowsChange(DataTableRange),
    /// A sortable title asked for this sort, or none.
    #[args(sort)]
    SortChange(Option<DataTableSort>),
    /// A row was pressed, after the selection it makes.
    #[args(event)]
    RowPress(DataTablePress),
    /// The selection moved (a press, or the arrow keys): the row and column, `null` for none.
    #[args(selection)]
    SelectionChange(Option<DataTableSelection>),
    /// An editable cell was changed: its row from 0 in the data, its column's key, and the text.
    #[args(row, key, value)]
    CellChange(u32, SharedString, SharedString),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Metrics {
    pub(crate) row: f32,
    pub(crate) text: f32,
}

/// Rows grow on phones so every row is a 44pt touch target.
pub(crate) fn metrics(size: Size, desktop: bool) -> Metrics {
    match (size, desktop) {
        (Size::Small, true) => Metrics {
            row: 28.0,
            text: 12.0,
        },
        (Size::Default, true) => Metrics {
            row: 36.0,
            text: 13.0,
        },
        (Size::Large, true) => Metrics {
            row: 44.0,
            text: 14.0,
        },
        (Size::Small, false) => Metrics {
            row: 44.0,
            text: 12.0,
        },
        (Size::Default, false) => Metrics {
            row: 48.0,
            text: 13.0,
        },
        (Size::Large, false) => Metrics {
            row: 56.0,
            text: 14.0,
        },
    }
}

/// Part looks as theme-token classes, so a theme or light/dark switch restyles the table without a rebuild.
fn classes() -> DataTableClasses {
    let mut c = DataTableClasses::default();
    let set = |slot: &mut Option<SharedString>, classes: &'static str| *slot = Some(classes.into());
    set(
        &mut c.root,
        "rounded-xs border border-border bg-background text-foreground",
    );
    set(
        &mut c.header,
        "border-b border-border text-muted-foreground uppercase text-[10px] tracking-[0.08em] font-medium",
    );
    set(&mut c.header_cell, "px-3");
    set(&mut c.header_cell_sorted, "text-foreground");
    set(&mut c.sort_indicator, "text-muted-foreground");
    set(
        &mut c.resize_handle,
        "bg-transparent group-hover:bg-border group-active:bg-primary",
    );
    set(&mut c.move_indicator, "bg-primary");
    set(&mut c.row, "border-b border-border");
    set(&mut c.row_hover, "bg-muted");
    set(&mut c.row_selected, "bg-primary text-primary-foreground");
    set(&mut c.row_active, "bg-muted");
    set(&mut c.cell, "px-3 font-mono tabular-nums");
    set(&mut c.cell_selected, "border border-primary");
    set(&mut c.cell_column_selected, "bg-secondary");
    set(&mut c.fixed_edge, "bg-border");
    c
}

/// NSH's table in the house look, its rows sized for the platform: what every table here builds on.
pub(crate) fn base(label: Prop<SharedString>, size: Prop<Size>) -> nsh_base::DataTableElement {
    let metrics = move || metrics(size.get(), is_desktop());
    nsh_base::data_table()
        .accessibility_label(move || Some(label.get()))
        .row_height(move || px(metrics().row))
        .font_size(move || px(metrics().text))
        .classes(classes())
        .flex_1()
}

/// `table.edit_cell` with the column's title and the row's number from 1.
fn cell_name(column: &str, row: u32) -> SharedString {
    copy::TABLE_EDIT_CELL
        .replace("{column}", column)
        .replace("{row}", &(row + 1).to_string())
        .into()
}

/// Where definition `column` shows: NSH moves fixed columns to the front in their order, and EditableTable's columns cannot move otherwise.
fn display_index(fixed: &[bool], column: usize) -> Option<usize> {
    let mut order: Vec<usize> = (0..fixed.len()).collect();
    order.sort_by_key(|&i| !fixed[i]);
    order.iter().position(|&i| i == column)
}

/// The text NSH shows in definition column `column` of `row`, `None` while the app has not served that row.
fn shown(api: &DataTableApi, fixed: &[bool], row: u32, column: u32) -> Option<SharedString> {
    let at = display_index(fixed, column as usize)?;
    api.dump(Some(row), Some(row + 1))
        .rows
        .into_iter()
        .next()
        .and_then(|cells| cells.into_iter().nth(at))
        .map(SharedString::from)
}

/// A table over any number of rows: only the rows in view are made, and the app serves pages of rows. EditableTable edits the selected cell in a field under the table, outside the table body that takes no pointer.
#[component]
pub fn DataTable(props: DataTableProps, cx: Scope<DataTableEvent>) -> impl IntoElement {
    let editable = props.variant.get_untracked() == DataTableVariant::Editable;
    let at = signal(None::<(u32, u32)>);
    let draft = signal(SharedString::default());
    let sent = signal(None::<((u32, u32), SharedString)>);
    let editing = signal(false);
    let table_ref = component_ref::<nsh_base::DataTable>();
    let source = computed(move || {
        props.data.with(|_| ());
        props.data_start.get();
        props.columns.with(|_| ());
        let (row, column) = at.get()?;
        let fixed: Vec<bool> = props.columns.with(|c| c.iter().map(|c| c.fixed).collect());
        match table_ref.api::<DataTableApi>() {
            Some(api) => shown(&api, &fixed, row, column),
            None => None,
        }
    });
    let commit = move |key: Option<(u32, u32)>, before: Option<SharedString>| {
        let (Some((row, column)), Some(before)) = (key, before) else {
            return;
        };
        let now = draft.get_untracked();
        if now == before || sent.get_untracked() == Some(((row, column), now.clone())) {
            return;
        }
        sent.set(Some(((row, column), now.clone())));
        let key = props
            .columns
            .with_untracked(|c| c.get(column as usize).map(|c| c.key.clone()))
            .unwrap_or_default();
        cx.emit(DataTableEvent::CellChange(row, key, now));
    };
    let columns = move || {
        let mut columns = props.columns.get();
        if editable {
            columns.iter_mut().for_each(|c| c.movable = Some(false));
        }
        columns
    };
    let table = base(props.label, props.size)
        .component_ref(&table_ref)
        .columns(columns)
        .data(props.data)
        .row_count(props.row_count)
        .data_start(props.data_start)
        .sort(props.sort)
        .on_visible_rows_change(move |range: &DataTableRange| {
            cx.emit(DataTableEvent::VisibleRowsChange(*range))
        })
        .on_sort_change(move |sort: &Option<DataTableSort>| {
            commit(at.get_untracked(), source.get_untracked());
            cx.emit(DataTableEvent::SortChange(sort.clone()))
        })
        .on_row_press(move |press: &DataTablePress| cx.emit(DataTableEvent::RowPress(*press)))
        .on_selection_change(move |s: &Option<DataTableSelection>| {
            commit(at.get_untracked(), source.get_untracked());
            at.set(s.and_then(|s| Some((s.row?, s.column?))));
            cx.emit(DataTableEvent::SelectionChange(*s))
        });
    if !editable {
        return table.into_element();
    }
    let table = table.cell_selectable(true);
    effect(move || {
        at.get();
        let now = source.get().unwrap_or_default();
        untracked(|| {
            sent.set(None);
            draft.set(now)
        });
    });
    let name = move || match at.get() {
        Some((row, column)) => props.columns.with(|c| {
            c.get(column as usize)
                .map(|c| cell_name(c.title.as_deref().unwrap_or(&c.key), row))
                .unwrap_or_default()
        }),
        None => SharedString::default(),
    };
    let editor = element_ref();
    editor.on_focus_in(move || editing.set(true));
    editor.on_focus_out(move || {
        editing.set(false);
        commit(at.get_untracked(), source.get_untracked())
    });
    let field = move || {
        // Escape reverts the draft first, so the blur Windows follows it with commits nothing; bound only while the editor has focus.
        effect(move || {
            if !editing.get() {
                return;
            }
            let always = KeyOptions {
                when: When::Always,
                ..KeyOptions::default()
            };
            on_key_with("escape", always, move |_| {
                draft.set(source.get_untracked().unwrap_or_default())
            });
        });
        view().element_ref(&editor).child(
            text_field()
                .label(name)
                .value(move || draft.get())
                .size(props.size)
                .disabled(move || source.get().is_none())
                .on_change(move |v: &SharedString| {
                    sent.set(None);
                    draft.set(v.clone())
                })
                .on_submit(move |_: &SharedString| {
                    sent.set(None);
                    commit(at.get_untracked(), source.get_untracked())
                }),
        )
    };
    view()
        .flex_col()
        .flex_1()
        .min_h(px(0.0))
        .gap(SPACE_SMALL)
        .child(table)
        .child(when(move || at.get().is_some(), field))
        .into_element()
}

alias!(
    DataTable,
    DataTableVariant::Default,
    #[doc = "A table over any number of rows, only the rows in view made."]
    VirtualTable
);
alias!(
    DataTable,
    DataTableVariant::Editable,
    #[doc = "A table whose selected cell edits in a field under it; Return reports the text."]
    EditableTable
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_columns_lead_in_their_order() {
        let fixed = [false, true, false, true];
        assert_eq!(display_index(&fixed, 1), Some(0));
        assert_eq!(display_index(&fixed, 3), Some(1));
        assert_eq!(display_index(&fixed, 0), Some(2));
        assert_eq!(display_index(&fixed, 2), Some(3));
        assert_eq!(display_index(&fixed, 4), None);
    }

    #[test]
    fn an_editable_cell_names_its_column_and_row() {
        assert_eq!(cell_name("Gain", 0), "Edit Gain, row 1");
    }

    #[test]
    fn rows_sit_on_the_grid_and_phones_get_44pt_rows() {
        for size in [Size::Small, Size::Default, Size::Large] {
            for desktop in [true, false] {
                assert_eq!(metrics(size, desktop).row % 4.0, 0.0);
            }
            assert!(metrics(size, false).row >= 44.0);
        }
    }
}
