//! 2257 FmeaTable: a failure mode and effects analysis: each failure mode with its effect, severity, occurrence and detection, the risk number worked out, and the highest risk named. (compose 247baaca)

use ely_nsh_base::{CaptionVariant, SpreadsheetGridEvent, SpreadsheetGridVariant, StackVariant, caption, spreadsheet_grid, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FmeaTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FmeaTableProps {
    /// Each mode: mode, effect, severity, occurrence, detection, risk formula.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// A grid or a ledger.
    #[prop(default)]
    pub variant: Prop<FmeaTableVariant>,
}

/// The looks of [`FmeaTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FmeaTableVariant {
    /// A grid.
    #[default]
    Grid,
    /// A ledger.
    Ledger,
}

/// What a [`FmeaTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FmeaTableEvent {
    /// A cell changed.
    #[args(row, column, text)]
    Edit(u32, u32, String),
}

/// a failure mode and effects analysis: each failure mode with its effect, severity, occurrence and detection, the risk number worked out, and the highest risk named.
#[component]
pub fn FmeaTable(props: FmeaTableProps, cx: Scope<FmeaTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let top = move || props.rows.with(|r| r.iter().max_by_key(|c| (2..5).map(|i| c.get(i).and_then(|v| v.trim().parse::<u32>().ok()).unwrap_or(0)).product::<u32>()).map(|c| { let rpn = (2..5).map(|i| c.get(i).and_then(|v| v.trim().parse::<u32>().ok()).unwrap_or(0)).product::<u32>(); (c.first().cloned().unwrap_or_default(), rpn) }));
            stack().variant(StackVariant::Column)
                .child(
                    spreadsheet_grid().label(copy::FM_TITLE()).columns(split(copy::FM_COLUMNS())).rows(props.rows).labels(split(copy::FM_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { FmeaTableVariant::Grid => SpreadsheetGridVariant::Grid, FmeaTableVariant::Ledger => SpreadsheetGridVariant::Ledger }))
                        .on_edit(move |e: &SpreadsheetGridEvent| if let SpreadsheetGridEvent::Edit(r, c, t) = e { cx.emit(FmeaTableEvent::Edit(*r, *c, t.clone())) })
                )
                .child(
                    caption().variant(CaptionVariant::Note).text(Prop::bind(move || top().map(|(m, n)| SharedString::from(copy::FM_TOP().replace("{mode}", &m).replace("{n}", &n.to_string()))).unwrap_or_default()))
                )
        })
    })
}
