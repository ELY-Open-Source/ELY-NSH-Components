//! 1067 MetricTileRow: a dashboard's headline figures in a row of tiles with their changes and traces, over a strip that picks the period they cover. (compose 3f0af7ff)

use ely_nsh_base::{Size, StackVariant, StatCardVariant, segmented_control, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MetricTileRow`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MetricTileRowProps {
    /// What each figure is.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// Each reading with its unit.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// Each change, signed.
    #[prop(default)]
    pub deltas: Prop<Vec<SharedString>>,
    /// Each figure's recent values.
    #[prop(default)]
    pub trends: Prop<Vec<Vec<f32>>>,
    /// Plate or ink tiles.
    #[prop(default)]
    pub variant: Prop<MetricTileRowVariant>,
}

/// The looks of [`MetricTileRow`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MetricTileRowVariant {
    /// Plates.
    #[default]
    Plate,
    /// Ink tiles.
    Ink,
}

/// What a [`MetricTileRow`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MetricTileRowEvent {
    /// Another period was chosen.
    #[args(period)]
    Period(u32),
}

/// a dashboard's headline figures in a row of tiles with their changes and traces, over a strip that picks the period they cover.
#[component]
pub fn MetricTileRow(props: MetricTileRowProps, cx: Scope<MetricTileRowEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let period = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let tiles = dynamic(move || stack().variant(StackVariant::Grid).columns(4).children(props.labels.get().into_iter().enumerate().map(|(i, label)| stat_card().label(label)
                .value(props.values.with(|v| v.get(i).cloned().unwrap_or_default())).delta(props.deltas.with(|d| d.get(i).cloned().unwrap_or_default()))
                .trend(props.trends.with(|t| t.get(i).cloned().unwrap_or_default())).up(copy::MR_UP()).down(copy::MR_DOWN())
                .period(ely_nsh_base::copy::parts(copy::MR_PERIODS()).into_iter().nth(period.get() as usize).unwrap_or_default())
                .variant(match props.variant.get() { MetricTileRowVariant::Plate => StatCardVariant::Plate, MetricTileRowVariant::Ink => StatCardVariant::Ink }))).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::MR_PERIOD()).items(split(copy::MR_PERIODS())).value(Prop::bind(move || period.get())).size(Size::Small)
                        .on_change(move |i: &u32| { period.set(*i); cx.emit(MetricTileRowEvent::Period(*i)) })
                )
                .child(
                    tiles
                )
        })
    })
}
