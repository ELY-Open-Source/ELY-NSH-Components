//! 2308 SwitchingOrder: a switching order: its number, each step with what it does, the step to carry out next, and a held key that carries it out. (compose df1b3680)

use ely_nsh_base::{HeadingVariant, HoldButtonVariant, StackVariant, StepsNavVariant, heading, hold_button, stack, steps_nav};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SwitchingOrder`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SwitchingOrderProps {
    /// The order number.
    #[prop(default)]
    pub number: Prop<SharedString>,
    /// Each step.
    #[prop(default)]
    pub steps: Prop<Vec<SharedString>>,
    /// What each step does.
    #[prop(default)]
    pub notes: Prop<Vec<SharedString>>,
    /// The next step.
    #[prop(default)]
    pub current: Prop<u32>,
    /// A column or a row.
    #[prop(default)]
    pub variant: Prop<SwitchingOrderVariant>,
}

/// The looks of [`SwitchingOrder`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SwitchingOrderVariant {
    /// A column.
    #[default]
    Column,
    /// A row.
    Row,
}

/// What a [`SwitchingOrder`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SwitchingOrderEvent {
    /// A step was carried out.
    #[args(step)]
    Execute(u32),
}

/// a switching order: its number, each step with what it does, the step to carry out next, and a held key that carries it out.
#[component]
pub fn SwitchingOrder(props: SwitchingOrderProps, cx: Scope<SwitchingOrderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let next = signal(props.current.get_untracked());
            effect(move || next.set(props.current.get()));
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::SW_TITLE()).index(props.number).variant(HeadingVariant::Title)
                )
                .child(
                    steps_nav().label(copy::SW_STEPS()).steps(props.steps).descriptions(props.notes).current(Prop::bind(move || next.get())).step(copy::SW_STEP()).done(copy::SW_DONE())
                        .variant(Prop::bind(move || match props.variant.get() { SwitchingOrderVariant::Column => StepsNavVariant::Column, SwitchingOrderVariant::Row => StepsNavVariant::Row }))
                )
                .child(
                    hold_button().label(copy::SW_EXECUTE()).variant(HoldButtonVariant::Confirm)
                        .on_confirm(move || { let n = next.get_untracked(); next.set((n + 1).min(props.steps.with(|s| s.len()) as u32)); cx.emit(SwitchingOrderEvent::Execute(n)) })
                )
        })
    })
}
