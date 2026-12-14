//! 1319 MacroKnobs: eight macro controls that each move several settings: a readout of the macro in focus against its saved value, the knobs in a grid, and a key to go back to the saved values. (compose 39f40aa2)

use ely_nsh_base::{ButtonVariant, ParameterReadoutVariant, Size, StackVariant, button, knob, parameter_readout, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MacroKnobs`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MacroKnobsProps {
    /// The macro names.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each macro's value, 0 to 1.
    #[prop(default)]
    pub values: Prop<Vec<f32>>,
    /// Each macro's saved value, 0 to 1.
    #[prop(default)]
    pub stored: Prop<Vec<f32>>,
    /// Ink or paper readout.
    #[prop(default)]
    pub variant: Prop<MacroKnobsVariant>,
}

/// The looks of [`MacroKnobs`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MacroKnobsVariant {
    /// An ink readout.
    #[default]
    Ink,
    /// A paper readout.
    Paper,
}

/// What a [`MacroKnobs`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MacroKnobsEvent {
    /// A macro moved.
    #[args(index, value)]
    Change(u32, f32),
    /// The saved values came back.
    Revert,
}

/// eight macro controls that each move several settings: a readout of the macro in focus against its saved value, the knobs in a grid, and a key to go back to the saved values.
#[component]
pub fn MacroKnobs(props: MacroKnobsProps, cx: Scope<MacroKnobsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let now = signal(props.values.get_untracked());
            effect(move || now.set(props.values.get()));
            let focus = signal(0u32);
            let grid = dynamic(move || stack().variant(StackVariant::Grid).columns(4).children(props.names.get().into_iter().enumerate().map(move |(i, n)| { let i = i as u32;
                knob().label(n).value(now.with_untracked(|v| v.get(i as usize).copied().unwrap_or(0.0))).min(0.0).max(1.0).step(0.01).size(Size::Small)
                    .on_change(move |v: &f32| { now.update(|a| if let Some(x) = a.get_mut(i as usize) { *x = *v }); focus.set(i); cx.emit(MacroKnobsEvent::Change(i, *v)) }) })).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    parameter_readout().label(copy::MK_READOUT()).names(props.names).values(Prop::bind(move || now.get())).stored(props.stored).value(Prop::bind(move || focus.get())).labels(split(copy::MK_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { MacroKnobsVariant::Ink => ParameterReadoutVariant::Ink, MacroKnobsVariant::Paper => ParameterReadoutVariant::Paper }))
                        .on_select(move |i: &u32| focus.set(*i))
                )
                .child(
                    grid
                )
                .child(
                    button().label(copy::MK_REVERT()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || { now.set(props.stored.get()); cx.emit(MacroKnobsEvent::Revert) })
                )
        })
    })
}
