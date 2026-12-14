//! 1519 SprinklerControl: the garden sprinklers: the zones to water, the minutes per zone, and a key to run them now. (compose 7fde77d6)

use ely_nsh_base::{ButtonVariant, CheckboxGroupVariant, NumberFieldVariant, NumberRange, Size, StackVariant, button, checkbox_group, number_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SprinklerControl`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SprinklerControlProps {
    /// The zones.
    #[prop(default)]
    pub zones: Prop<Vec<SharedString>>,
    /// The zones picked.
    #[prop(default)]
    pub chosen: Prop<Vec<SharedString>>,
    /// The minutes per zone.
    #[prop(default)]
    pub minutes: Prop<f64>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<SprinklerControlVariant>,
}

/// The looks of [`SprinklerControl`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SprinklerControlVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`SprinklerControl`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SprinklerControlEvent {
    /// The zones picked changed.
    #[args(zones)]
    Zones(Vec<String>),
    /// The minutes changed.
    #[args(minutes)]
    Minutes(f64),
    /// Run now was pressed.
    Run,
}

/// the garden sprinklers: the zones to water, the minutes per zone, and a key to run them now.
#[component]
pub fn SprinklerControl(props: SprinklerControlProps, cx: Scope<SprinklerControlEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    checkbox_group().label(copy::SK_ZONES()).items(props.zones).value(props.chosen).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { SprinklerControlVariant::List => CheckboxGroupVariant::List, SprinklerControlVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| cx.emit(SprinklerControlEvent::Zones(v.clone())))
                )
                .child(
                    number_field().label(copy::SK_MINUTES()).value(props.minutes).range(NumberRange::new(1.0, 60.0, 1.0)).units(split(copy::SK_UNITS())).variant(NumberFieldVariant::Stepper).size(Size::Small)
                        .on_change(move |v: &f64| cx.emit(SprinklerControlEvent::Minutes(*v)))
                )
                .child(
                    button().label(copy::SK_RUN()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(SprinklerControlEvent::Run))
                )
        })
    })
}
