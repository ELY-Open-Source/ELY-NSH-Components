//! 1477 RenderProgress: one render running: how far it is, the frame, speed, time spent and time left, and a key to cancel. (compose dd463052)

use ely_nsh_base::{ButtonVariant, KpiStripVariant, ProgressRingVariant, Size, StackVariant, button, kpi_strip, progress_ring, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RenderProgress`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RenderProgressProps {
    /// How far it is, 0 to 100.
    #[prop(default)]
    pub progress: Prop<f64>,
    /// The frame, speed, time spent and time left, as shown.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// Ticks or segments ring.
    #[prop(default)]
    pub variant: Prop<RenderProgressVariant>,
}

/// The looks of [`RenderProgress`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RenderProgressVariant {
    /// A ticked ring.
    #[default]
    Ticks,
    /// A segmented ring.
    Segments,
}

/// What a [`RenderProgress`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RenderProgressEvent {
    /// Cancel was pressed.
    Cancel,
}

/// one render running: how far it is, the frame, speed, time spent and time left, and a key to cancel.
#[component]
pub fn RenderProgress(props: RenderProgressProps, cx: Scope<RenderProgressEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    progress_ring().label(copy::RG_LABEL()).value(props.progress).format(copy::RG_RING())
                        .variant(Prop::bind(move || match props.variant.get() { RenderProgressVariant::Ticks => ProgressRingVariant::Ticks, RenderProgressVariant::Segments => ProgressRingVariant::Segments }))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            kpi_strip().label(copy::RG_FIGURES()).items(split(copy::RG_NAMES())).values(props.figures).variant(KpiStripVariant::Strip)
                        )
                        .child(
                            button().label(copy::RG_CANCEL()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(RenderProgressEvent::Cancel))
                        )
                )
        })
    })
}
