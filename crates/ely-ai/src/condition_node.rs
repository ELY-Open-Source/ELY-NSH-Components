//! 2607 ConditionNode: a branch on the board: rules on the data joined by all or any, and lamps for which way the last run went. (compose 20975926)

use ely_nsh_base::{LedIndicatorVariant, StackVariant, led_indicator, query_builder, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ConditionNode`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ConditionNodeProps {
    /// The fields a rule can test.
    #[prop(default)]
    pub fields: Prop<Vec<SharedString>>,
    /// The last run: 0 none, 1 true, 2 false.
    #[prop(default)]
    pub result: Prop<u32>,
    /// Accent, signal or ink lamps.
    #[prop(default)]
    pub variant: Prop<ConditionNodeVariant>,
}

/// The looks of [`ConditionNode`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ConditionNodeVariant {
    /// Accent.
    #[default]
    Accent,
    /// Signal.
    Signal,
    /// Ink.
    Ink,
}

/// What a [`ConditionNode`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ConditionNodeEvent {
    /// The rule changed.
    #[args(rule)]
    Change(String),
}

/// a branch on the board: rules on the data joined by all or any, and lamps for which way the last run went.
#[component]
pub fn ConditionNode(props: ConditionNodeProps, cx: Scope<ConditionNodeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let lamp = move || match props.variant.get() { ConditionNodeVariant::Accent => LedIndicatorVariant::Accent, ConditionNodeVariant::Signal => LedIndicatorVariant::Signal, ConditionNodeVariant::Ink => LedIndicatorVariant::Ink };
            stack().variant(StackVariant::Column)
                .child(
                    query_builder().title(copy::CO_TITLE()).fields(props.fields).operators(split(copy::CO_OPERATORS())).placeholder(copy::CO_HINT()).combinators(split(copy::CO_JOINS())).add(copy::CO_ADD()).remove(copy::CO_REMOVE()).preview(copy::CO_PREVIEW())
                        .on_change(move |v: &String| cx.emit(ConditionNodeEvent::Change(v.clone())))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            led_indicator().label(copy::CO_TRUE()).lit(Prop::bind(move || props.result.get() == 1)).on(copy::CO_TAKEN()).off(copy::CO_IDLE()).variant(Prop::bind(lamp))
                        )
                        .child(
                            led_indicator().label(copy::CO_FALSE()).lit(Prop::bind(move || props.result.get() == 2)).on(copy::CO_TAKEN()).off(copy::CO_IDLE()).variant(Prop::bind(lamp))
                        )
                )
        })
    })
}
