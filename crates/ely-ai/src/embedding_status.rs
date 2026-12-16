//! 2571 EmbeddingStatus: embedding a knowledge base: a ring for the share embedded, the documents, chunks, vectors and failures, a lamp while it runs, and a key to embed again. (compose 20975926)

use ely_nsh_base::{ButtonVariant, KpiStripVariant, LedIndicatorVariant, ProgressRingVariant, Size, StackVariant, button, kpi_strip, led_indicator, progress_ring, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EmbeddingStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EmbeddingStatusProps {
    /// Chunks embedded.
    #[prop(default)]
    pub done: Prop<f64>,
    /// Chunks in all.
    #[prop(default)]
    pub total: Prop<f64>,
    /// Documents, chunks, vectors and failures.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// Embedding now.
    #[prop(default)]
    pub running: Prop<bool>,
    /// Ticks or segments.
    #[prop(default)]
    pub variant: Prop<EmbeddingStatusVariant>,
}

/// The looks of [`EmbeddingStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EmbeddingStatusVariant {
    /// Ticks.
    #[default]
    Ticks,
    /// Segments.
    Segments,
}

/// What a [`EmbeddingStatus`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EmbeddingStatusEvent {
    /// Embed again was pressed.
    Rebuild,
}

/// embedding a knowledge base: a ring for the share embedded, the documents, chunks, vectors and failures, a lamp while it runs, and a key to embed again.
#[component]
pub fn EmbeddingStatus(props: EmbeddingStatusProps, cx: Scope<EmbeddingStatusEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            progress_ring().label(copy::EM_TITLE()).format(copy::EM_PERCENT())
                                .value(Prop::bind(move || { let t = props.total.get(); if t <= 0.0 { 0.0 } else { (props.done.get() / t * 100.0).clamp(0.0, 100.0) } }))
                                .variant(Prop::bind(move || match props.variant.get() { EmbeddingStatusVariant::Ticks => ProgressRingVariant::Ticks, EmbeddingStatusVariant::Segments => ProgressRingVariant::Segments }))
                        )
                        .child(
                            led_indicator().label(copy::EM_STATE()).lit(props.running).on(copy::EM_RUNNING()).off(copy::EM_IDLE()).variant(LedIndicatorVariant::Signal)
                        )
                )
                .child(
                    kpi_strip().label(copy::EM_FIGURES()).items(split(copy::EM_TERMS())).values(props.figures).variant(KpiStripVariant::Ink)
                )
                .child(
                    button().label(copy::EM_REBUILD()).variant(ButtonVariant::Outline).size(Size::Small).disabled(props.running).on_press(move || cx.emit(EmbeddingStatusEvent::Rebuild))
                )
        })
    })
}
