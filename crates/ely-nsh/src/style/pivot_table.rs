//! PivotTable: records summed by row and column, with a total row and column, on the house table.

use nsh_base::{DataTableAlign, DataTableColumn, DataTableRows};
use nsh_core::prelude::*;

use super::{data_table::base, tokens::Size};
use crate::copy;

/// One record of a [`PivotTable`]: its row, its column and the amount it adds.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct PivotRecord {
    /// The row it is summed into.
    pub row: SharedString,
    /// The column it is summed into.
    pub column: SharedString,
    /// The amount.
    pub value: f64,
}

/// The look of a [`PivotTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PivotTableVariant {
    /// Sums with a total row and column.
    #[default]
    Default,
}

/// The props of [`PivotTable`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PivotTableProps {
    /// What screen readers call the table.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The records; rows and columns come in the order they first appear.
    #[prop(default)]
    pub records: Prop<Vec<PivotRecord>>,
    /// The title of the row-name column.
    #[prop(default)]
    pub row_title: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PivotTableVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// Sums by row and column: the row names, the column names, and per row its sums then its total; the last row totals each column.
#[derive(Debug, PartialEq)]
struct Pivot {
    rows: Vec<SharedString>,
    columns: Vec<SharedString>,
    sums: Vec<Vec<f64>>,
}

fn pivot(records: &[PivotRecord]) -> Pivot {
    let mut rows: Vec<SharedString> = Vec::new();
    let mut columns: Vec<SharedString> = Vec::new();
    for r in records {
        if !rows.contains(&r.row) {
            rows.push(r.row.clone());
        }
        if !columns.contains(&r.column) {
            columns.push(r.column.clone());
        }
    }
    let width = columns.len() + 1;
    let mut sums = vec![vec![0.0; width]; rows.len() + 1];
    for r in records {
        let y = rows
            .iter()
            .position(|n| *n == r.row)
            .expect("row was collected");
        let x = columns
            .iter()
            .position(|n| *n == r.column)
            .expect("column was collected");
        for (y, x) in [
            (y, x),
            (y, width - 1),
            (rows.len(), x),
            (rows.len(), width - 1),
        ] {
            sums[y][x] += r.value;
        }
    }
    Pivot {
        rows,
        columns,
        sums,
    }
}

fn column(key: String, title: SharedString, align: DataTableAlign) -> DataTableColumn {
    let mut c = DataTableColumn::default();
    c.key = key.into();
    c.title = Some(title);
    c.align = align;
    c
}

/// The sums as NSH table columns and rows; column keys are positions, so any names work.
fn table(p: &Pivot, row_title: SharedString) -> (Vec<DataTableColumn>, DataTableRows) {
    let mut columns = vec![column("r".into(), row_title, DataTableAlign::Start)];
    let titles = p
        .columns
        .iter()
        .cloned()
        .chain([SharedString::from(copy::TABLE_TOTAL)]);
    columns.extend(
        titles
            .enumerate()
            .map(|(i, t)| column(format!("c{i}"), t, DataTableAlign::End)),
    );
    let names = p
        .rows
        .iter()
        .map(|r| r.to_string())
        .chain([copy::TABLE_TOTAL.to_owned()]);
    let mut rows = DataTableRows::new(p.sums.len()).texts("r", names);
    for x in 0..=p.columns.len() {
        rows = rows.numbers(&format!("c{x}"), p.sums.iter().map(|r| r[x]));
    }
    (columns, rows)
}

/// The table is rebuilt from the records whenever they change.
#[component]
pub fn PivotTable(props: PivotTableProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let built = computed(move || table(&props.records.with(|r| pivot(r)), props.row_title.get()));
    base(props.label, props.size)
        .columns(move || built.with(|b| b.0.clone()))
        .data(move || built.with(|b| b.1.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(row: &'static str, column: &'static str, value: f64) -> PivotRecord {
        PivotRecord {
            row: row.into(),
            column: column.into(),
            value,
        }
    }

    #[test]
    fn sums_rows_columns_and_totals() {
        let p = pivot(&[
            rec("Bass", "Mon", 2.0),
            rec("Keys", "Tue", 3.0),
            rec("Bass", "Mon", 1.0),
        ]);
        assert_eq!(p.rows, ["Bass", "Keys"]);
        assert_eq!(p.columns, ["Mon", "Tue"]);
        assert_eq!(p.sums, [[3.0, 0.0, 3.0], [0.0, 3.0, 3.0], [3.0, 3.0, 6.0]]);
    }

    #[test]
    fn no_records_leaves_only_the_total_row() {
        let p = pivot(&[]);
        assert_eq!(p.sums, [[0.0]]);
    }
}
