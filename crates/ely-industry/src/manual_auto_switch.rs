//! 2199 ManualAutoSwitch: a manual, auto or cascade selector: a stepped knob for the mode, what the chosen mode means, and a lamp when the selector is held. (compose 0b56c0d9)

use ely_nsh_base::{CaptionVariant, LedIndicatorVariant, Size, StackVariant, SteppedKnobVariant, caption, led_indicator, stack, stepped_knob};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ManualAutoSwitch`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ManualAutoSwitchProps {
    /// The loop or drive tag.
    #[prop(default)]
    pub tag: Prop<SharedString>,
    /// 0 manual, 1 auto, 2 cascade.
    #[prop(default)]
    pub mode: Prop<u32>,
    /// Whether a permit holds the mode.
    #[prop(default)]
    pub locked: Prop<bool>,
    /// Outline or inverse knob.
    #[prop(default)]
    pub variant: Prop<ManualAutoSwitchVariant>,
}

/// The looks of [`ManualAutoSwitch`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ManualAutoSwitchVariant {
    /// An outline knob.
    #[default]
    Outline,
    /// An inverse knob.
    Inverse,
}

/// What a [`ManualAutoSwitch`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ManualAutoSwitchEvent {
    /// The mode was turned.
    #[args(mode)]
    Change(u32),
}

/// a manual, auto or cascade selector: a stepped knob for the mode, what the chosen mode means, and a lamp when the selector is held.
#[component]
pub fn ManualAutoSwitch(props: ManualAutoSwitchProps, cx: Scope<ManualAutoSwitchEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(props.mode.get_untracked());
            effect(move || at.set(props.mode.get()));
            stack().variant(StackVariant::Row)
                .child(
                    stepped_knob().label(props.tag).positions(split(copy::MA_MODES())).value(Prop::bind(move || at.get()))
                        .variant(Prop::bind(move || match props.variant.get() { ManualAutoSwitchVariant::Outline => SteppedKnobVariant::Outline, ManualAutoSwitchVariant::Inverse => SteppedKnobVariant::Inverse }))
                        .on_change(move |i: &u32| if !props.locked.get_untracked() { at.set(*i); cx.emit(ManualAutoSwitchEvent::Change(*i)) })
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            caption().variant(CaptionVariant::Figure).text(Prop::bind(move || split(copy::MA_MEANINGS()).get(at.get() as usize).cloned().unwrap_or_default()))
                        )
                        .child(
                            led_indicator().label(copy::MA_HELD()).lit(props.locked).on(copy::MA_HELD_ON()).off(copy::MA_HELD_OFF()).variant(LedIndicatorVariant::Accent).size(Size::Small)
                        )
                )
        })
    })
}
