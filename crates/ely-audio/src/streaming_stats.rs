//! 1386 StreamingStats: how a release streams: the total with its change and trend, streams per day as a line, and the top countries as a table. (compose 39f40aa2)

use ely_nsh_base::{DataTableVariant, LineChartVariant, Size, StackVariant, StatCardVariant, data_table, line_chart, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StreamingStats`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StreamingStatsProps {
    /// The streams, as shown.
    #[prop(default)]
    pub total: Prop<SharedString>,
    /// The change, signed.
    #[prop(default)]
    pub delta: Prop<SharedString>,
    /// Recent weekly totals, oldest first.
    #[prop(default)]
    pub trend: Prop<Vec<f32>>,
    /// The day names along the axis.
    #[prop(default)]
    pub days: Prop<Vec<SharedString>>,
    /// Streams per day.
    #[prop(default)]
    pub daily: Prop<Vec<f64>>,
    /// Rows: country, streams, share.
    #[prop(default)]
    pub countries: Prop<Vec<Vec<SharedString>>>,
    /// Plate or ink card.
    #[prop(default)]
    pub variant: Prop<StreamingStatsVariant>,
}

/// The looks of [`StreamingStats`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StreamingStatsVariant {
    /// A plate.
    #[default]
    Plate,
    /// Ink.
    Ink,
}

/// What a [`StreamingStats`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StreamingStatsEvent {
    /// A country row was pressed.
    #[args(country)]
    Select(u32),
}

/// how a release streams: the total with its change and trend, streams per day as a line, and the top countries as a table.
#[component]
pub fn StreamingStats(props: StreamingStatsProps, cx: Scope<StreamingStatsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stat_card().label(copy::SR_TOTAL()).value(props.total).delta(props.delta).up(copy::SR_UP()).down(copy::SR_DOWN()).period(copy::SR_PERIOD()).trend(props.trend)
                        .variant(Prop::bind(move || match props.variant.get() { StreamingStatsVariant::Plate => StatCardVariant::Plate, StreamingStatsVariant::Ink => StatCardVariant::Ink }))
                )
                .child(
                    line_chart().label(copy::SR_DAILY()).series(split(copy::SR_SERIES())).values(Prop::bind(move || vec![props.daily.get()])).ticks(props.days).unit(copy::SR_UNIT()).variant(LineChartVariant::Area)
                )
                .child(
                    data_table().columns(split(copy::SR_COLUMNS())).rows(props.countries).label(copy::SR_TABLE()).empty(copy::SR_EMPTY()).sort(copy::SR_SORT()).variant(DataTableVariant::Ledger).size(Size::Small)
                        .on_select(move |i: &u32| cx.emit(StreamingStatsEvent::Select(*i)))
                )
        })
    })
}
