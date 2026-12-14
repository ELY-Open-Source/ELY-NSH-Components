//! 1936 NoiseSuppression: the noise filter on your microphone: a switch, how hard it works, and lamps for the noise taken out. (compose 514165b9)

use ely_nsh_base::{FieldSetVariant, LedBarVariant, RadioGroupVariant, Size, StackVariant, SwitchVariant, field_set, led_bar, radio_group, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NoiseSuppression`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NoiseSuppressionProps {
    /// The filter is on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// 0 low, 1 high, 2 automatic.
    #[prop(default)]
    pub level: Prop<u32>,
    /// How much noise it takes out now, 0 to 1.
    #[prop(default)]
    pub removed: Prop<f32>,
    /// A filled or dot switch.
    #[prop(default)]
    pub variant: Prop<NoiseSuppressionVariant>,
}

/// The looks of [`NoiseSuppression`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NoiseSuppressionVariant {
    /// A filled switch.
    #[default]
    Fill,
    /// A dot switch.
    Dot,
}

/// What a [`NoiseSuppression`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NoiseSuppressionEvent {
    /// The filter was turned on or off.
    #[args(on)]
    Change(bool),
    /// How hard it works changed.
    #[args(level)]
    Level(u32),
}

/// the noise filter on your microphone: a switch, how hard it works, and lamps for the noise taken out.
#[component]
pub fn NoiseSuppression(props: NoiseSuppressionProps, cx: Scope<NoiseSuppressionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let on = signal(props.checked.get_untracked());
            effect(move || on.set(props.checked.get()));
            field_set().legend(copy::NS_TITLE()).note(copy::NS_NOTE()).variant(FieldSetVariant::Rail)
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            switch().label(copy::NS_LABEL()).hint(copy::NS_HINT()).on(copy::NS_ON()).off(copy::NS_OFF()).checked(on)
                                .variant(Prop::bind(move || match props.variant.get() { NoiseSuppressionVariant::Fill => SwitchVariant::Fill, NoiseSuppressionVariant::Dot => SwitchVariant::Dot }))
                                .on_change(move |v: &bool| { on.set(*v); cx.emit(NoiseSuppressionEvent::Change(*v)) })
                        )
                        .child(
                            radio_group().label(copy::NS_LEVEL()).items(split(copy::NS_LEVELS())).value(props.level).disabled(Prop::bind(move || !on.get())).variant(RadioGroupVariant::List).size(Size::Small)
                                .on_change(move |i: &u32| cx.emit(NoiseSuppressionEvent::Level(*i)))
                        )
                        .child(
                            led_bar().label(copy::NS_REMOVED()).readout(copy::NS_READ()).segments(12u32).variant(LedBarVariant::Block).size(Size::Small)
                                .value(Prop::bind(move || if on.get() { props.removed.get() } else { 0.0 }))
                        )
                )
        })
    })
}
