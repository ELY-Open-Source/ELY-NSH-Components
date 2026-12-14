//! 0900 DrugInteractionAlert: two medicines that interact: the warning at its severity, how they interact, what it does and how to manage it, a reason picked to go ahead anyway, and keys to change the order or override. (compose 3d84b62d)

use ely_nsh_base::{AlertVariant, ButtonGroupVariant, DescriptionListVariant, RadioGroupVariant, StackVariant, alert, button_group, description_list, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DrugInteractionAlert`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DrugInteractionAlertProps {
    /// The two medicines.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The warning in one line.
    #[prop(default)]
    pub body: Prop<SharedString>,
    /// Mechanism, effect, management.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// 0 minor, 1 moderate, 2 major.
    #[prop(default)]
    pub severity: Prop<u32>,
    /// Reason rows or cards.
    #[prop(default)]
    pub variant: Prop<DrugInteractionAlertVariant>,
}

/// The looks of [`DrugInteractionAlert`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DrugInteractionAlertVariant {
    /// Reason rows.
    #[default]
    List,
    /// Reason cards.
    Card,
}

/// What a [`DrugInteractionAlert`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DrugInteractionAlertEvent {
    /// Changing the order was chosen.
    Change,
    /// The warning was overridden.
    #[args(reason)]
    Override(u32),
}

/// two medicines that interact: the warning at its severity, how they interact, what it does and how to manage it, a reason picked to go ahead anyway, and keys to change the order or override.
#[component]
pub fn DrugInteractionAlert(props: DrugInteractionAlertProps, cx: Scope<DrugInteractionAlertEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let reason = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    alert().title(props.title).body(props.body).variant(Prop::bind(move || match props.severity.get() { 0 => AlertVariant::Info, 1 => AlertVariant::Warning, _ => AlertVariant::Danger }))
                )
                .child(
                    description_list().title(copy::DI_DETAILS()).terms(split(copy::DI_TERMS())).details(props.details).variant(DescriptionListVariant::Rows)
                )
                .child(
                    radio_group().label(copy::DI_REASON()).items(split(copy::DI_REASONS())).value(Prop::bind(move || reason.get())).on_change(move |i: &u32| reason.set(*i))
                        .variant(Prop::bind(move || match props.variant.get() { DrugInteractionAlertVariant::List => RadioGroupVariant::List, DrugInteractionAlertVariant::Card => RadioGroupVariant::Card }))
                )
                .child(
                    button_group().label(copy::DI_ACTIONS()).items(split(copy::DI_KEYS())).variant(ButtonGroupVariant::Primary)
                        .on_press(move |i: &u32| cx.emit(if *i == 0 { DrugInteractionAlertEvent::Change } else { DrugInteractionAlertEvent::Override(reason.get()) }))
                )
        })
    })
}
