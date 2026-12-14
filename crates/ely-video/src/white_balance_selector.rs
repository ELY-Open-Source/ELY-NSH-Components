//! 1450 WhiteBalanceSelector: white balance: the presets as a column of modes, and the color temperature to drag. (compose dd463052)

use ely_nsh_base::{ModeSelectorVariant, NumberRange, Size, StackVariant, mode_selector, scrubbable_number, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WhiteBalanceSelector`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WhiteBalanceSelectorProps {
    /// The presets, top to bottom.
    #[prop(default)]
    pub presets: Prop<Vec<SharedString>>,
    /// The preset in use.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The color temperature.
    #[prop(default)]
    pub kelvin: Prop<f64>,
    /// Bone or ink keys.
    #[prop(default)]
    pub variant: Prop<WhiteBalanceSelectorVariant>,
}

/// The looks of [`WhiteBalanceSelector`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WhiteBalanceSelectorVariant {
    /// Bone keys.
    #[default]
    Bone,
    /// Ink keys.
    Ink,
}

/// What a [`WhiteBalanceSelector`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WhiteBalanceSelectorEvent {
    /// Another preset was chosen.
    #[args(preset)]
    Preset(u32),
    /// The temperature moved.
    #[args(kelvin)]
    Kelvin(f64),
}

/// white balance: the presets as a column of modes, and the color temperature to drag.
#[component]
pub fn WhiteBalanceSelector(props: WhiteBalanceSelectorProps, cx: Scope<WhiteBalanceSelectorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    mode_selector().label(copy::WB_PRESETS()).modes(props.presets).value(props.value).labels(split(copy::WB_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { WhiteBalanceSelectorVariant::Bone => ModeSelectorVariant::Bone, WhiteBalanceSelectorVariant::Ink => ModeSelectorVariant::Ink }))
                        .on_change(move |i: &u32| cx.emit(WhiteBalanceSelectorEvent::Preset(*i)))
                )
                .child(
                    scrubbable_number().label(copy::WB_KELVIN()).format(copy::WB_K()).value(props.kelvin).range(NumberRange::new(2000.0, 10000.0, 50.0)).size(Size::Small).on_change(move |v: &f64| cx.emit(WhiteBalanceSelectorEvent::Kelvin(*v)))
                )
        })
    })
}
