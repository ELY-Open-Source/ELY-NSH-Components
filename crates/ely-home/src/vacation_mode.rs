//! 1591 VacationMode: vacation mode: a power key, the dates away, and what the home does meanwhile. (compose 7fde77d6)

use ely_nsh_base::{CheckboxGroupVariant, DatePickerVariant, Size, StackVariant, checkbox_group, date_picker, power_toggle, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VacationMode`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VacationModeProps {
    /// Vacation mode is on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The dates away, as start/end.
    #[prop(default)]
    pub dates: Prop<SharedString>,
    /// What the home does, chosen.
    #[prop(default)]
    pub chosen: Prop<Vec<SharedString>>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<VacationModeVariant>,
}

/// The looks of [`VacationMode`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VacationModeVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`VacationMode`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VacationModeEvent {
    /// Vacation mode was switched.
    #[args(on)]
    Change(bool),
    /// The dates changed.
    #[args(range)]
    Dates(String),
    /// What the home does changed.
    #[args(chosen)]
    Does(Vec<String>),
}

/// vacation mode: a power key, the dates away, and what the home does meanwhile.
#[component]
pub fn VacationMode(props: VacationModeProps, cx: Scope<VacationModeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    power_toggle().label(copy::VM_LABEL()).on(copy::VM_ON()).off(copy::VM_OFF()).checked(props.checked).on_change(move |v: &bool| cx.emit(VacationModeEvent::Change(*v)))
                )
                .child(
                    date_picker().label(copy::VM_DATES()).value(props.dates).keys(split(copy::VM_KEYS())).weekdays(split(copy::VM_WEEKDAYS())).months(split(copy::VM_MONTHS())).variant(DatePickerVariant::Range).size(Size::Small)
                        .on_change(move |d: &String| cx.emit(VacationModeEvent::Dates(d.clone())))
                )
                .child(
                    checkbox_group().label(copy::VM_DOES()).items(split(copy::VM_ACTIONS())).value(props.chosen).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { VacationModeVariant::List => CheckboxGroupVariant::List, VacationModeVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| cx.emit(VacationModeEvent::Does(v.clone())))
                )
        })
    })
}
