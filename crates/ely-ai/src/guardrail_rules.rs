//! 2626 GuardrailRules: the guardrails on an agent: each rule to turn on with what it checks, what happens when one trips, and a key to add a rule. (compose 56501100)

use ely_nsh_base::{ButtonVariant, CheckboxGroupVariant, Size, StackVariant, button, checkbox_group, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GuardrailRules`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GuardrailRulesProps {
    /// Each rule.
    #[prop(default)]
    pub rules: Prop<Vec<SharedString>>,
    /// What each checks.
    #[prop(default)]
    pub notes: Prop<Vec<SharedString>>,
    /// The rules turned on.
    #[prop(default)]
    pub enabled: Prop<Vec<SharedString>>,
    /// On a trip: block, warn or log.
    #[prop(default)]
    pub action: Prop<u32>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<GuardrailRulesVariant>,
}

/// The looks of [`GuardrailRules`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GuardrailRulesVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`GuardrailRules`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GuardrailRulesEvent {
    /// Rules were turned on or off.
    #[args(rules)]
    Change(Vec<String>),
    /// The action changed.
    #[args(action)]
    Action(u32),
    /// Add was pressed.
    Add,
}

/// the guardrails on an agent: each rule to turn on with what it checks, what happens when one trips, and a key to add a rule.
#[component]
pub fn GuardrailRules(props: GuardrailRulesProps, cx: Scope<GuardrailRulesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    checkbox_group().label(copy::GR_TITLE()).items(props.rules).hints(props.notes).value(props.enabled)
                        .variant(Prop::bind(move || match props.variant.get() { GuardrailRulesVariant::List => CheckboxGroupVariant::List, GuardrailRulesVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| cx.emit(GuardrailRulesEvent::Change(v.clone())))
                )
                .child(
                    segmented_control().label(copy::GR_ACTION()).items(split(copy::GR_ACTIONS())).value(props.action).size(Size::Small).on_change(move |i: &u32| cx.emit(GuardrailRulesEvent::Action(*i)))
                )
                .child(
                    button().label(copy::GR_ADD()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(GuardrailRulesEvent::Add))
                )
        })
    })
}
