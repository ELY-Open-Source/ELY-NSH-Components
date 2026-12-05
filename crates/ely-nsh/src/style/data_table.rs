//! DataTable: NSH's virtualized table in the house look: mono cells, hairline rules, uppercase titles.

use nsh_base::{
    DataTableClasses, DataTableColumn, DataTablePress, DataTableRange, DataTableRows, DataTableSort,
};
use nsh_core::prelude::*;

use super::tokens::Size;

/// The look of a [`DataTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DataTableVariant {
    #[default]
    Default,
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
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Metrics {
    row: f32,
    text: f32,
}

/// Rows grow on phones so every row is a 44pt touch target.
fn metrics(size: Size, desktop: bool) -> Metrics {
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
    set(&mut c.row, "border-b border-border/60");
    set(&mut c.row_hover, "bg-muted");
    set(&mut c.row_selected, "bg-primary/12");
    set(&mut c.row_active, "bg-muted");
    set(&mut c.cell, "px-3 font-mono tabular-nums");
    set(&mut c.cell_selected, "border border-primary");
    set(&mut c.cell_column_selected, "bg-primary/8");
    set(&mut c.fixed_edge, "bg-border");
    c
}

/// A table over any number of rows: only the rows in view are made, and the app serves pages of rows.
#[component]
pub fn DataTable(props: DataTableProps, cx: Scope<DataTableEvent>) -> impl IntoElement {
    let metrics = move || metrics(props.size.get(), is_desktop());
    nsh_base::data_table()
        .columns(props.columns)
        .data(props.data)
        .row_count(props.row_count)
        .data_start(props.data_start)
        .sort(props.sort)
        .accessibility_label(move || Some(props.label.get()))
        .row_height(move || px(metrics().row))
        .font_size(move || px(metrics().text))
        .classes(classes())
        .on_visible_rows_change(move |range: &DataTableRange| {
            cx.emit(DataTableEvent::VisibleRowsChange(*range))
        })
        .on_sort_change(move |sort: &Option<DataTableSort>| {
            cx.emit(DataTableEvent::SortChange(sort.clone()))
        })
        .on_row_press(move |press: &DataTablePress| cx.emit(DataTableEvent::RowPress(*press)))
        .flex_1()
}

#[cfg(test)]
mod tests {
    use super::*;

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
