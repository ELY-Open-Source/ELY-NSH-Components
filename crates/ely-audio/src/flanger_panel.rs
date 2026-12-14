//! 1359 FlangerPanel: a flanger: the sweep on a moving scope, delay and feedback on a double knob, and flipping the feedback negative. (compose 39f40aa2)

use ely_nsh_base::{DualKnobEvent, DualKnobVariant, OscilloscopeVariant, Size, StackVariant, dual_knob, oscilloscope, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FlangerPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FlangerPanelProps {
    /// One period of the sweep, -1 to 1.
    #[prop(default)]
    pub samples: Prop<Vec<f32>>,
    /// Sweeps per second.
    #[prop(default)]
    pub rate: Prop<f32>,
    /// The delay, 0 to 1 of 10 ms.
    #[prop(default)]
    pub delay: Prop<f32>,
    /// The feedback, 0 to 1.
    #[prop(default)]
    pub feedback: Prop<f32>,
    /// The feedback is negative.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Outline or inverse knob.
    #[prop(default)]
    pub variant: Prop<FlangerPanelVariant>,
}

/// The looks of [`FlangerPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FlangerPanelVariant {
    /// An outlined knob.
    #[default]
    Outline,
    /// An inverse knob.
    Inverse,
}

/// What a [`FlangerPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FlangerPanelEvent {
    /// A ring moved: 0 delay, 1 feedback.
    #[args(ring, value)]
    Change(u32, f32),
    /// Negative was switched.
    #[args(on)]
    Negative(bool),
}

/// a flanger: the sweep on a moving scope, delay and feedback on a double knob, and flipping the feedback negative.
#[component]
pub fn FlangerPanel(props: FlangerPanelProps, cx: Scope<FlangerPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    oscilloscope().label(copy::FL_SWEEP()).samples(props.samples).rate(props.rate).variant(OscilloscopeVariant::Inverse).size(Size::Small)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            dual_knob().labels(split(copy::FL_RINGS())).outer(props.delay).inner(props.feedback).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { FlangerPanelVariant::Outline => DualKnobVariant::Outline, FlangerPanelVariant::Inverse => DualKnobVariant::Inverse }))
                                .on_change(move |e: &DualKnobEvent| { let DualKnobEvent::Change(k, v) = e; cx.emit(FlangerPanelEvent::Change(*k, *v)) })
                        )
                        .child(
                            switch().label(copy::FL_NEGATIVE()).hint(copy::FL_NEGATIVE_HINT()).on(copy::FL_ON()).off(copy::FL_OFF()).checked(props.checked).size(Size::Small).on_change(move |v: &bool| cx.emit(FlangerPanelEvent::Negative(*v)))
                        )
                )
        })
    })
}
