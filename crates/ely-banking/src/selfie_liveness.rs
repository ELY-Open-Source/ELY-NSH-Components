//! 0572 SelfieLiveness: proving a live face: the next move spelled on a dot-matrix strip, the camera beside it, a segmented ring filling as each move is caught. (compose e926d1c2)

use ely_nsh_base::{CameraCaptureVariant, DotMatrixDisplayVariant, ProgressRingVariant, Size, StackVariant, camera_capture, dot_matrix_display, progress_ring, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SelfieLiveness`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SelfieLivenessProps {
    /// The camera feed; empty shows the plate.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Ink or paper strip.
    #[prop(default)]
    pub variant: Prop<SelfieLivenessVariant>,
    /// The strip's dot pitch.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`SelfieLiveness`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SelfieLivenessVariant {
    /// An ink strip.
    #[default]
    Ink,
    /// A paper strip.
    Paper,
}

/// What a [`SelfieLiveness`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SelfieLivenessEvent {
    /// Every move was caught.
    Done,
}

/// proving a live face: the next move spelled on a dot-matrix strip, the camera beside it, a segmented ring filling as each move is caught.
#[component]
pub fn SelfieLiveness(props: SelfieLivenessProps, cx: Scope<SelfieLivenessEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let caught = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let moves = ely_nsh_base::copy::parts(copy::SL_MOVES()).into_iter().count() as u32;
            stack().variant(StackVariant::Center)
                .child(
                    dot_matrix_display().label(copy::SL_PROMPT()).messages(split(copy::SL_MOVES())).value(Prop::bind(move || caught.get().min(moves.saturating_sub(1)))).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { SelfieLivenessVariant::Ink => DotMatrixDisplayVariant::Ink, SelfieLivenessVariant::Paper => DotMatrixDisplayVariant::Paper }))
                )
                .child(
                    camera_capture().label(copy::SL_VIEWFINDER()).src(props.src).labels(split(copy::SL_CAMERA())).variant(CameraCaptureVariant::Photo)
                        .on_capture(move || { caught.set((caught.get() + 1).min(moves)); if caught.get() == moves { cx.emit(SelfieLivenessEvent::Done) } })
                )
                .child(
                    progress_ring().label(copy::SL_PROGRESS()).format(copy::SL_PERCENT()).variant(ProgressRingVariant::Segments).size(Size::Small)
                        .value(Prop::bind(move || if moves > 0 { caught.get() as f64 / moves as f64 * 100.0 } else { 0.0 }))
                )
        })
    })
}
