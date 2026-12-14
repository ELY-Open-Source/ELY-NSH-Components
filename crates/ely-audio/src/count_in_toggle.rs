//! 1334 CountInToggle: a count before recording starts: the count-in on or off, how many bars it counts, and a lamp per beat of the count. (compose 39f40aa2)

use ely_nsh_base::{LedIndicatorVariant, Size, StackVariant, led_indicator, power_toggle, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CountInToggle`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CountInToggleProps {
    /// The count-in is on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The bar counts to choose.
    #[prop(default)]
    pub bars: Prop<Vec<SharedString>>,
    /// The bar count in use.
    #[prop(default)]
    pub chosen: Prop<u32>,
    /// The beat counted now, from 0; past the last when idle.
    #[prop(default)]
    pub beat: Prop<u32>,
    /// Accent or signal lamps.
    #[prop(default)]
    pub variant: Prop<CountInToggleVariant>,
}

/// The looks of [`CountInToggle`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CountInToggleVariant {
    /// Accent lamps.
    #[default]
    Accent,
    /// Signal lamps.
    Signal,
}

/// What a [`CountInToggle`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CountInToggleEvent {
    /// The count-in was switched.
    #[args(on)]
    Toggle(bool),
    /// Another bar count was chosen.
    #[args(count)]
    Bars(u32),
}

/// a count before recording starts: the count-in on or off, how many bars it counts, and a lamp per beat of the count.
#[component]
pub fn CountInToggle(props: CountInToggleProps, cx: Scope<CountInToggleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let lamps = dynamic(move || stack().variant(StackVariant::Row).children((0..4u32).map(move |i| led_indicator().label(SharedString::from((i + 1).to_string())).lit(props.beat.get() == i).on(copy::CI_BEAT_ON()).off(copy::CI_BEAT_OFF()).size(Size::Small)
                .variant(match props.variant.get() { CountInToggleVariant::Accent => LedIndicatorVariant::Accent, CountInToggleVariant::Signal => LedIndicatorVariant::Signal }))).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    power_toggle().label(copy::CI_COUNT()).on(copy::CI_ON()).off(copy::CI_OFF()).checked(props.checked).size(Size::Small).on_change(move |v: &bool| cx.emit(CountInToggleEvent::Toggle(*v)))
                )
                .child(
                    segmented_control().label(copy::CI_BARS()).items(props.bars).value(props.chosen).size(Size::Small).on_change(move |i: &u32| cx.emit(CountInToggleEvent::Bars(*i)))
                )
                .child(
                    lamps
                )
        })
    })
}
