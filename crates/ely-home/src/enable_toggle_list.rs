//! 1594 EnableToggleList: every automation with its own switch, to turn many on or off at once. (compose 7fde77d6)

use ely_nsh_base::{HeadingVariant, Size, StackVariant, SwitchVariant, heading, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EnableToggleList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EnableToggleListProps {
    /// The automations.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// The automations turned on.
    #[prop(default)]
    pub on: Prop<Vec<SharedString>>,
    /// Fill or dot switches.
    #[prop(default)]
    pub variant: Prop<EnableToggleListVariant>,
}

/// The looks of [`EnableToggleList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EnableToggleListVariant {
    /// Fill switches.
    #[default]
    Fill,
    /// Dot switches.
    Dot,
}

/// What a [`EnableToggleList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EnableToggleListEvent {
    /// The automations turned on changed.
    #[args(names)]
    Change(Vec<String>),
}

/// every automation with its own switch, to turn many on or off at once.
#[component]
pub fn EnableToggleList(props: EnableToggleListProps, cx: Scope<EnableToggleListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let on = signal(props.on.get_untracked());
            effect(move || on.set(props.on.get()));
            let rows = dynamic(move || {
              let look = match props.variant.get() { EnableToggleListVariant::Fill => SwitchVariant::Fill, EnableToggleListVariant::Dot => SwitchVariant::Dot };
              stack().variant(StackVariant::Column).children(props.names.get().into_iter().map(move |n| {
                let key = n.clone();
                switch().label(n.clone()).on(copy::EN_ON()).off(copy::EN_OFF()).checked(on.with_untracked(|v| v.contains(&n))).variant(look).size(Size::Small)
                  .on_change(move |v: &bool| { on.update(|s| { s.retain(|x| *x != key); if *v { s.push(key.clone()) } }); cx.emit(EnableToggleListEvent::Change(on.with_untracked(|s| s.iter().map(|x| x.to_string()).collect()))) }).into_element()
              }).collect::<Vec<_>>())
            });
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::EN_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    rows
                )
        })
    })
}
