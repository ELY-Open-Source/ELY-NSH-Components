//! 2294 GoldenBatch: a batch against the golden batch: each phase's measures for both on a radar, the batch's progress, and how closely it matches. (compose 247baaca)

use ely_nsh_base::{HeadingVariant, ProgressBarVariant, RadarChartVariant, StackVariant, heading, progress_bar, radar_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GoldenBatch`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GoldenBatchProps {
    /// The batch.
    #[prop(default)]
    pub batch: Prop<SharedString>,
    /// The golden batch's measures.
    #[prop(default)]
    pub golden: Prop<Vec<f64>>,
    /// This batch's measures.
    #[prop(default)]
    pub current: Prop<Vec<f64>>,
    /// Batch done, 0 to 100 percent.
    #[prop(default)]
    pub progress: Prop<f64>,
    /// The match in percent.
    #[prop(default)]
    pub score: Prop<u32>,
    /// Filled or outline.
    #[prop(default)]
    pub variant: Prop<GoldenBatchVariant>,
}

/// The looks of [`GoldenBatch`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GoldenBatchVariant {
    /// Filled.
    #[default]
    Filled,
    /// Outline.
    Outline,
}

/// a batch against the golden batch: each phase's measures for both on a radar, the batch's progress, and how closely it matches.
#[component]
pub fn GoldenBatch(props: GoldenBatchProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.batch).index(Prop::bind(move || SharedString::from(copy::GB_MATCH().replace("{n}", &props.score.get().to_string())))).variant(HeadingVariant::Section)
                )
                .child(
                    radar_chart().label(copy::GB_TITLE()).axes(split(copy::GB_AXES())).series(split(copy::GB_SERIES())).values(Prop::bind(move || vec![props.golden.get(), props.current.get()]))
                        .variant(Prop::bind(move || match props.variant.get() { GoldenBatchVariant::Filled => RadarChartVariant::Filled, GoldenBatchVariant::Outline => RadarChartVariant::Outline }))
                )
                .child(
                    progress_bar().label(copy::GB_PROGRESS()).value(props.progress).format(copy::GB_PERCENT()).variant(ProgressBarVariant::Fill)
                )
        })
    })
}
