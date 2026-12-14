//! 0755 StockMovementLog: every movement of stock in time order: receipts, picks and adjustments counted as readings above, who did what below, filtered by kind, with earlier entries loaded on request. (compose ad5a89da)

use ely_nsh_base::{ActivityLogVariant, KpiStripVariant, StackVariant, activity_log, kpi_strip, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StockMovementLog`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StockMovementLogProps {
    /// Who moved it.
    #[prop(default)]
    pub actors: Prop<Vec<SharedString>>,
    /// What moved, from where to where.
    #[prop(default)]
    pub actions: Prop<Vec<SharedString>>,
    /// Each entry's kind, one of the filter words after the first.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// When.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// A ledger or lines.
    #[prop(default)]
    pub variant: Prop<StockMovementLogVariant>,
}

/// The looks of [`StockMovementLog`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StockMovementLogVariant {
    /// A ledger.
    #[default]
    Ledger,
    /// Lines.
    Lines,
}

/// What a [`StockMovementLog`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StockMovementLogEvent {
    /// The filter changed.
    #[args(kind)]
    Filter(u32),
    /// Earlier entries were asked for.
    Earlier,
}

/// every movement of stock in time order: receipts, picks and adjustments counted as readings above, who did what below, filtered by kind, with earlier entries loaded on request.
#[component]
pub fn StockMovementLog(props: StockMovementLogProps, cx: Scope<StockMovementLogEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let kinds = move || split(copy::ML_WORDS()).into_iter().skip(1).take(3).collect::<Vec<_>>();
            let counts = move || props.kinds.with(|k| kinds().into_iter().map(|w| SharedString::from(k.iter().filter(|x| **x == w).count().to_string())).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::ML_COUNTS()).items(Prop::bind(kinds)).values(Prop::bind(counts)).variant(KpiStripVariant::Ink)
                )
                .child(
                    activity_log().label(copy::ML_LABEL()).actors(props.actors).actions(props.actions).kinds(props.kinds).times(props.times).labels(split(copy::ML_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { StockMovementLogVariant::Ledger => ActivityLogVariant::Ledger, StockMovementLogVariant::Lines => ActivityLogVariant::Lines }))
                        .on_filter(move |i: &u32| cx.emit(StockMovementLogEvent::Filter(*i)))
                        .on_earlier(move || cx.emit(StockMovementLogEvent::Earlier))
                )
        })
    })
}
