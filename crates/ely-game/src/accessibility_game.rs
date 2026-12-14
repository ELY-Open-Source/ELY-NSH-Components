//! 2101 AccessibilityGame: play your way: a colour filter, aim assist strength, game speed, and the helps to turn on, such as holding instead of mashing and less camera shake. (compose d6285785)

use ely_nsh_base::{CheckboxGroupVariant, NumberRange, RadioGroupVariant, Size, SliderVariant, checkbox_group, form, radio_group, slider};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AccessibilityGame`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AccessibilityGameProps {
    /// The colour filter: 0 off.
    #[prop(default)]
    pub filter: Prop<u32>,
    /// Aim assist strength, 0 to 100.
    #[prop(default)]
    pub assist: Prop<f64>,
    /// Game speed, 50 to 100 percent.
    #[prop(default)]
    pub speed: Prop<f64>,
    /// The helps turned on.
    #[prop(default)]
    pub helps: Prop<Vec<SharedString>>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<AccessibilityGameVariant>,
}

/// The looks of [`AccessibilityGame`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AccessibilityGameVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`AccessibilityGame`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AccessibilityGameEvent {
    /// The colour filter changed.
    #[args(filter)]
    Filter(u32),
}

/// play your way: a colour filter, aim assist strength, game speed, and the helps to turn on, such as holding instead of mashing and less camera shake.
#[component]
pub fn AccessibilityGame(props: AccessibilityGameProps, cx: Scope<AccessibilityGameEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            form().title(copy::AG_TITLE())
                .child(
                    radio_group().label(copy::AG_FILTER()).items(split(copy::AG_FILTERS())).value(props.filter).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { AccessibilityGameVariant::List => RadioGroupVariant::List, AccessibilityGameVariant::Card => RadioGroupVariant::Card }))
                        .on_change(move |i: &u32| cx.emit(AccessibilityGameEvent::Filter(*i)))
                )
                .child(
                    slider().label(copy::AG_ASSIST()).range(NumberRange::new(0.0, 100.0, 1.0)).format(copy::AG_PERCENT()).value(Prop::bind(move || vec![props.assist.get()]))
                )
                .child(
                    slider().label(copy::AG_SPEED()).range(NumberRange::new(50.0, 100.0, 1.0)).format(copy::AG_PERCENT()).value(Prop::bind(move || vec![props.speed.get()])).variant(SliderVariant::Steps)
                )
                .child(
                    checkbox_group().label(copy::AG_HELPS()).items(split(copy::AG_HELP_NAMES())).hints(split(copy::AG_HELP_HINTS())).value(props.helps)
                        .variant(Prop::bind(move || match props.variant.get() { AccessibilityGameVariant::List => CheckboxGroupVariant::List, AccessibilityGameVariant::Card => CheckboxGroupVariant::Card }))
                )
        })
    })
}
