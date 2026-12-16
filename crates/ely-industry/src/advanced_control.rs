//! 2291 AdvancedControl: the advanced controller: off, advisory or closed loop, and each controlled variable's value against its target, one picked to read out. (compose 247baaca)

use ely_nsh_base::{ParameterReadoutVariant, SegmentedControlVariant, StackVariant, parameter_readout, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AdvancedControl`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AdvancedControlProps {
    /// Each controlled variable.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each one's value.
    #[prop(default)]
    pub values: Prop<Vec<f32>>,
    /// Each one's target.
    #[prop(default)]
    pub targets: Prop<Vec<f32>>,
    /// 0 off, 1 advisory, 2 closed loop.
    #[prop(default)]
    pub mode: Prop<u32>,
    /// Ink or paper readout.
    #[prop(default)]
    pub variant: Prop<AdvancedControlVariant>,
}

/// The looks of [`AdvancedControl`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AdvancedControlVariant {
    /// An ink readout.
    #[default]
    Ink,
    /// A paper readout.
    Paper,
}

/// What a [`AdvancedControl`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AdvancedControlEvent {
    /// The mode was switched.
    #[args(mode)]
    Mode(u32),
}

/// the advanced controller: off, advisory or closed loop, and each controlled variable's value against its target, one picked to read out.
#[component]
pub fn AdvancedControl(props: AdvancedControlProps, cx: Scope<AdvancedControlEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let focus = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::AC_MODE()).items(split(copy::AC_MODES())).value(props.mode).variant(SegmentedControlVariant::Solid).on_change(move |i: &u32| cx.emit(AdvancedControlEvent::Mode(*i)))
                )
                .child(
                    parameter_readout().label(copy::AC_VARIABLES()).names(props.names).values(props.values).stored(props.targets).value(Prop::bind(move || focus.get())).labels(split(copy::AC_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { AdvancedControlVariant::Ink => ParameterReadoutVariant::Ink, AdvancedControlVariant::Paper => ParameterReadoutVariant::Paper }))
                        .on_select(move |i: &u32| focus.set(*i))
                )
        })
    })
}
