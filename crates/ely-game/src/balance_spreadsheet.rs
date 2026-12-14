//! 2176 BalanceSpreadsheet: tuning the numbers: a sheet of levels and their values with live formulas, and the curve of the chosen column drawn beside it. (compose d6285785)

use ely_nsh_base::{LineChartVariant, SpreadsheetGridEvent, SpreadsheetGridVariant, StackVariant, line_chart, spreadsheet_grid, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BalanceSpreadsheet`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BalanceSpreadsheetProps {
    /// The columns' captions.
    #[prop(default)]
    pub columns: Prop<Vec<SharedString>>,
    /// The cells, by row.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// The curve drawn.
    #[prop(default)]
    pub curve: Prop<Vec<f64>>,
    /// A grid or ledger.
    #[prop(default)]
    pub variant: Prop<BalanceSpreadsheetVariant>,
}

/// The looks of [`BalanceSpreadsheet`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BalanceSpreadsheetVariant {
    /// A grid.
    #[default]
    Grid,
    /// A ledger.
    Ledger,
}

/// What a [`BalanceSpreadsheet`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BalanceSpreadsheetEvent {
    /// A cell changed.
    #[args(row, column, text)]
    Edit(u32, u32, String),
}

/// tuning the numbers: a sheet of levels and their values with live formulas, and the curve of the chosen column drawn beside it.
#[component]
pub fn BalanceSpreadsheet(props: BalanceSpreadsheetProps, cx: Scope<BalanceSpreadsheetEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    spreadsheet_grid().label(copy::BS_TITLE()).columns(props.columns).rows(props.rows).labels(split(copy::BS_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { BalanceSpreadsheetVariant::Grid => SpreadsheetGridVariant::Grid, BalanceSpreadsheetVariant::Ledger => SpreadsheetGridVariant::Ledger }))
                        .on_edit(move |e: &SpreadsheetGridEvent| if let SpreadsheetGridEvent::Edit(r, c, v) = e { cx.emit(BalanceSpreadsheetEvent::Edit(*r, *c, v.clone())) })
                )
                .child(
                    line_chart().label(copy::BS_CURVE()).series(vec![SharedString::from(copy::BS_CURVE())]).values(Prop::bind(move || vec![props.curve.get()]))
                        .ticks(Prop::bind(move || props.curve.with(|c| (1..=c.len()).map(|n| SharedString::from(n.to_string())).collect::<Vec<_>>()))).variant(LineChartVariant::Line)
                )
        })
    })
}
