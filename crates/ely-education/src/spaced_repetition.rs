//! 0942 SpacedRepetition: today's review queue: new, learning and due counts on a strip, the reviews done each day of recent weeks as a heat grid, and a key that starts the session. (compose 0ca0a536)

use ely_nsh_base::{ButtonVariant, HeatmapVariant, KpiStripVariant, StackVariant, button, heatmap, kpi_strip, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SpacedRepetition`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SpacedRepetitionProps {
    /// New, learning and due today.
    #[prop(default)]
    pub counts: Prop<Vec<SharedString>>,
    /// The week names, oldest first.
    #[prop(default)]
    pub weeks: Prop<Vec<SharedString>>,
    /// Reviews done each day, one row per week.
    #[prop(default)]
    pub reviews: Prop<Vec<Vec<f64>>>,
    /// Cells or dots.
    #[prop(default)]
    pub variant: Prop<SpacedRepetitionVariant>,
}

/// The looks of [`SpacedRepetition`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SpacedRepetitionVariant {
    /// Cells.
    #[default]
    Cells,
    /// Dots.
    Dots,
}

/// What a [`SpacedRepetition`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SpacedRepetitionEvent {
    /// A review session was started.
    Start,
}

/// today's review queue: new, learning and due counts on a strip, the reviews done each day of recent weeks as a heat grid, and a key that starts the session.
#[component]
pub fn SpacedRepetition(props: SpacedRepetitionProps, cx: Scope<SpacedRepetitionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::SR_TODAY()).items(split(copy::SR_COUNTS())).values(props.counts).variant(KpiStripVariant::Strip)
                )
                .child(
                    heatmap().label(copy::SR_HISTORY()).rows(props.weeks).columns(split(copy::SR_DAYS())).values(props.reviews).legend(split(copy::SR_LEGEND()))
                        .variant(Prop::bind(move || match props.variant.get() { SpacedRepetitionVariant::Cells => HeatmapVariant::Cells, SpacedRepetitionVariant::Dots => HeatmapVariant::Dots }))
                )
                .child(
                    button().label(copy::SR_START()).variant(ButtonVariant::Primary).on_press(move || cx.emit(SpacedRepetitionEvent::Start))
                )
        })
    })
}
