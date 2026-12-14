//! 1530 AwayModeToggle: away mode: a switch, and what it does while on, each ticked or not. (compose 7fde77d6)

use ely_nsh_base::{CheckboxGroupVariant, Size, StackVariant, SwitchVariant, checkbox_group, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AwayModeToggle`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AwayModeToggleProps {
    /// Away mode is on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The things away mode does.
    #[prop(default)]
    pub actions: Prop<Vec<SharedString>>,
    /// Fill or dot switch.
    #[prop(default)]
    pub variant: Prop<AwayModeToggleVariant>,
}

/// The looks of [`AwayModeToggle`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AwayModeToggleVariant {
    /// A fill switch.
    #[default]
    Fill,
    /// A dot switch.
    Dot,
}

/// What a [`AwayModeToggle`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AwayModeToggleEvent {
    /// Away mode was switched.
    #[args(on)]
    Change(bool),
    /// The things it does changed.
    #[args(chosen)]
    Actions(Vec<String>),
}

/// away mode: a switch, and what it does while on, each ticked or not.
#[component]
pub fn AwayModeToggle(props: AwayModeToggleProps, cx: Scope<AwayModeToggleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    switch().label(copy::AW_LABEL()).hint(copy::AW_HINT()).on(copy::AW_ON()).off(copy::AW_OFF()).checked(props.checked)
                        .variant(Prop::bind(move || match props.variant.get() { AwayModeToggleVariant::Fill => SwitchVariant::Fill, AwayModeToggleVariant::Dot => SwitchVariant::Dot }))
                        .on_change(move |v: &bool| cx.emit(AwayModeToggleEvent::Change(*v)))
                )
                .child(
                    checkbox_group().label(copy::AW_DOES()).items(split(copy::AW_ACTIONS())).value(props.actions).size(Size::Small).variant(CheckboxGroupVariant::List)
                        .on_change(move |v: &Vec<String>| cx.emit(AwayModeToggleEvent::Actions(v.clone())))
                )
        })
    })
}
