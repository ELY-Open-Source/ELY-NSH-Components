//! 0775 LaneRateTable: contracted rates per lane in an editable sheet of origin, destination, mode, rate and valid-to, narrowed by a search; each edit reported. (compose ad5a89da)

use ely_nsh_base::{SearchFieldVariant, SpreadsheetGridEvent, SpreadsheetGridVariant, StackVariant, search_field, spreadsheet_grid, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LaneRateTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LaneRateTableProps {
    /// Each lane: origin, destination, mode, rate, valid to.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// A grid or a ledger.
    #[prop(default)]
    pub variant: Prop<LaneRateTableVariant>,
}

/// The looks of [`LaneRateTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LaneRateTableVariant {
    /// A grid.
    #[default]
    Grid,
    /// A ledger.
    Ledger,
}

/// What a [`LaneRateTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LaneRateTableEvent {
    /// A rate was edited.
    #[args(lane, column, value)]
    Edit(u32, u32, String),
}

/// contracted rates per lane in an editable sheet of origin, destination, mode, rate and valid-to, narrowed by a search; each edit reported.
#[component]
pub fn LaneRateTable(props: LaneRateTableProps, cx: Scope<LaneRateTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shown = move || props.rows.with(|r| { let q = query.get().to_lowercase(); (0..r.len()).filter(|&i| q.is_empty() || r[i].iter().take(2).any(|c| c.to_lowercase().contains(&q))).collect::<Vec<_>>() });
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::LR_SEARCH()).placeholder(copy::LR_PLACEHOLDER()).clear(copy::LR_CLEAR()).variant(SearchFieldVariant::Quiet).on_change(move |q: &String| query.set(q.clone())).on_clear(move || query.set(String::new()))
                )
                .child(
                    spreadsheet_grid().label(copy::LR_LABEL()).columns(split(copy::LR_COLUMNS())).labels(split(copy::LR_WORDS()))
                        .rows(Prop::bind(move || props.rows.with(|r| shown().into_iter().map(|i| r[i].clone()).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { LaneRateTableVariant::Grid => SpreadsheetGridVariant::Grid, LaneRateTableVariant::Ledger => SpreadsheetGridVariant::Ledger }))
                        .on_edit(move |e: &SpreadsheetGridEvent| if let SpreadsheetGridEvent::Edit(r, c, v) = e { if let Some(&at) = shown().get(*r as usize) { cx.emit(LaneRateTableEvent::Edit(at as u32, *c, v.clone())) } })
                )
        })
    })
}
