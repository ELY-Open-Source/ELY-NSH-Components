//! 1421 StabilizePanel: the stabilizer: the method, the smoothing, how far the analysis has run, and a key to analyse. (compose dd463052)

use ely_nsh_base::{ButtonVariant, NumberRange, ProgressRingVariant, Size, SliderVariant, StackVariant, button, progress_ring, segmented_control, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StabilizePanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StabilizePanelProps {
    /// The smoothing, 0 to 100.
    #[prop(default)]
    pub smoothing: Prop<f64>,
    /// How far the analysis has run, 0 to 100.
    #[prop(default)]
    pub progress: Prop<f64>,
    /// Ticks or segments ring.
    #[prop(default)]
    pub variant: Prop<StabilizePanelVariant>,
}

/// The looks of [`StabilizePanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StabilizePanelVariant {
    /// A ticked ring.
    #[default]
    Ticks,
    /// A segmented ring.
    Segments,
}

/// What a [`StabilizePanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StabilizePanelEvent {
    /// The method changed: 0 smooth motion, 1 no motion.
    #[args(method)]
    Method(u32),
    /// The smoothing moved.
    #[args(share)]
    Smoothing(f64),
    /// Analyse was pressed.
    Analyze,
}

/// the stabilizer: the method, the smoothing, how far the analysis has run, and a key to analyse.
#[component]
pub fn StabilizePanel(props: StabilizePanelProps, cx: Scope<StabilizePanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::SB_METHOD()).items(split(copy::SB_METHODS())).size(Size::Small).on_change(move |i: &u32| cx.emit(StabilizePanelEvent::Method(*i)))
                )
                .child(
                    slider().label(copy::SB_SMOOTHING()).format(copy::SB_PERCENT()).value(Prop::bind(move || vec![props.smoothing.get()])).range(NumberRange::new(0.0, 100.0, 1.0)).variant(SliderVariant::Bar).size(Size::Small)
                        .on_change(move |v: &Vec<f64>| cx.emit(StabilizePanelEvent::Smoothing(v.first().copied().unwrap_or(0.0))))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            progress_ring().label(copy::SB_ANALYSIS()).value(props.progress).format(copy::SB_RING()).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { StabilizePanelVariant::Ticks => ProgressRingVariant::Ticks, StabilizePanelVariant::Segments => ProgressRingVariant::Segments }))
                        )
                        .child(
                            button().label(copy::SB_ANALYZE()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(StabilizePanelEvent::Analyze))
                        )
                )
        })
    })
}
