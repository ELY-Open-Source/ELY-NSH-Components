//! 1358 PhaserPanel: a phaser: rate and depth on one pad, the number of stages, and the feedback as a ring of lamps. (compose 39f40aa2)

use ely_nsh_base::{LedRingVariant, Size, StackVariant, XYPadEvent, XYPadVariant, led_ring, segmented_control, stack, xy_pad};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PhaserPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PhaserPanelProps {
    /// The rate and the depth, 0 to 1.
    #[prop(default)]
    pub motion: Prop<Vec<f32>>,
    /// The stage count chosen.
    #[prop(default)]
    pub stages: Prop<u32>,
    /// The feedback, 0 to 1.
    #[prop(default)]
    pub feedback: Prop<f32>,
    /// Grid or scope pad.
    #[prop(default)]
    pub variant: Prop<PhaserPanelVariant>,
}

/// The looks of [`PhaserPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PhaserPanelVariant {
    /// A grid pad.
    #[default]
    Grid,
    /// A scope pad.
    Scope,
}

/// What a [`PhaserPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PhaserPanelEvent {
    /// The puck settled.
    #[args(rate, depth)]
    Change(f32, f32),
    /// Another stage count was chosen.
    #[args(stages)]
    Stages(u32),
    /// The feedback moved.
    #[args(feedback)]
    Feedback(f32),
}

/// a phaser: rate and depth on one pad, the number of stages, and the feedback as a ring of lamps.
#[component]
pub fn PhaserPanel(props: PhaserPanelProps, cx: Scope<PhaserPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    xy_pad().label(copy::PH_PAD()).labels(split(copy::PH_WORDS())).value(props.motion).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { PhaserPanelVariant::Grid => XYPadVariant::Grid, PhaserPanelVariant::Scope => XYPadVariant::Scope }))
                        .on_change(move |e: &XYPadEvent| { let XYPadEvent::Change(x, y) = e; cx.emit(PhaserPanelEvent::Change(*x, *y)) })
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            segmented_control().label(copy::PH_STAGES()).items(split(copy::PH_STAGE_COUNTS())).value(props.stages).size(Size::Small).on_change(move |i: &u32| cx.emit(PhaserPanelEvent::Stages(*i)))
                        )
                        .child(
                            led_ring().label(copy::PH_FEEDBACK()).modes(split(copy::PH_MODES())).value(props.feedback).mode(1).readout(copy::PH_READOUT()).variant(LedRingVariant::Signal).size(Size::Small)
                                .on_change(move |v: &f32| cx.emit(PhaserPanelEvent::Feedback(*v)))
                        )
                )
        })
    })
}
