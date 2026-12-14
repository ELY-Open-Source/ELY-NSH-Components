//! 0441 StressTestTable: historical and hypothetical shocks with their portfolio impact, the impacts ranked as bars beside the table. (compose b5d59089)

use ely_nsh_base::{BarChartVariant, DataTableVariant, StackVariant, bar_chart, data_table, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StressTestTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StressTestTableProps {
    /// Scenario names.
    #[prop(default)]
    pub scenarios: Prop<Vec<SharedString>>,
    /// Portfolio impact per scenario, percent.
    #[prop(default)]
    pub impacts: Prop<Vec<f64>>,
    /// Scenario, shock, impact and worst position per scenario.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Ledger or outline rows.
    #[prop(default)]
    pub variant: Prop<StressTestTableVariant>,
}

/// The looks of [`StressTestTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StressTestTableVariant {
    /// Ruled ledger rows.
    #[default]
    Ledger,
    /// Outlined rows.
    Outline,
}

/// What a [`StressTestTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StressTestTableEvent {
    /// A scenario was opened.
    #[args(index)]
    Select(u32),
}

/// historical and hypothetical shocks with their portfolio impact, the impacts ranked as bars beside the table.
#[component]
pub fn StressTestTable(props: StressTestTableProps, cx: Scope<StressTestTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    data_table().label(copy::ST_TITLE()).columns(split(copy::ST_COLUMNS())).rows(props.rows)
                        .variant(Prop::bind(move || match props.variant.get() { StressTestTableVariant::Ledger => DataTableVariant::Ledger, StressTestTableVariant::Outline => DataTableVariant::Outline }))
                        .on_select(move |i: &u32| cx.emit(StressTestTableEvent::Select(*i)))
                )
                .child(
                    bar_chart().label(copy::ST_IMPACT()).series(split(copy::ST_SERIES())).categories(props.scenarios).unit(copy::ST_UNIT()).variant(BarChartVariant::Grouped)
                        .values(Prop::bind(move || props.impacts.with(|v| v.iter().map(|x| vec![*x]).collect::<Vec<_>>())))
                )
        })
    })
}
