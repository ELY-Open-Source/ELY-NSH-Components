//! 1134 WorkflowAutomation: a rule that acts on its own: when it fires, the conditions that must hold, the steps it then takes in order, and a switch to run it. (compose ffc44666)

use ely_nsh_base::{ButtonVariant, DynamicFieldListVariant, RadioGroupVariant, Size, StackVariant, button, dynamic_field_list, query_builder, radio_group, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WorkflowAutomation`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WorkflowAutomationProps {
    /// What can start it.
    #[prop(default)]
    pub triggers: Prop<Vec<SharedString>>,
    /// The fields a condition can test.
    #[prop(default)]
    pub fields: Prop<Vec<SharedString>>,
    /// The tests a condition can use.
    #[prop(default)]
    pub operators: Prop<Vec<SharedString>>,
    /// The steps to start with.
    #[prop(default)]
    pub steps: Prop<Vec<SharedString>>,
    /// Steps as slots or rows.
    #[prop(default)]
    pub variant: Prop<WorkflowAutomationVariant>,
}

/// The looks of [`WorkflowAutomation`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WorkflowAutomationVariant {
    /// Slots.
    #[default]
    Slots,
    /// Rows.
    Rows,
}

/// What a [`WorkflowAutomation`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WorkflowAutomationEvent {
    /// The rule was saved.
    #[args(trigger, conditions, steps, on)]
    Save(u32, String, Vec<String>, bool),
}

/// a rule that acts on its own: when it fires, the conditions that must hold, the steps it then takes in order, and a switch to run it.
#[component]
pub fn WorkflowAutomation(props: WorkflowAutomationProps, cx: Scope<WorkflowAutomationEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let trigger = signal(0u32);
            let query = signal(String::new());
            let steps = signal(None::<Vec<String>>);
            let on = signal(true);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    radio_group().label(copy::WA_WHEN()).items(props.triggers).value(Prop::bind(move || trigger.get())).variant(RadioGroupVariant::Card).size(Size::Small).on_change(move |i: &u32| trigger.set(*i))
                )
                .child(
                    query_builder().title(copy::WA_IF()).fields(props.fields).operators(props.operators).placeholder(copy::WA_VALUE()).combinators(split(copy::WA_JOINS())).add(copy::WA_ADD_RULE()).remove(copy::WA_REMOVE_RULE()).preview(copy::WA_PREVIEW())
                        .on_change(move |v: &String| query.set(v.clone()))
                )
                .child(
                    dynamic_field_list().title(copy::WA_THEN()).item_label(copy::WA_STEP()).items(props.steps).max(8).add(copy::WA_ADD_STEP()).limit(copy::WA_LIMIT()).actions(split(copy::WA_STEP_KEYS()))
                        .variant(Prop::bind(move || match props.variant.get() { WorkflowAutomationVariant::Slots => DynamicFieldListVariant::Slots, WorkflowAutomationVariant::Rows => DynamicFieldListVariant::Rows }))
                        .on_change(move |v: &Vec<String>| steps.set(Some(v.clone())))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            switch().label(copy::WA_ON()).on(copy::WA_RUNS()).off(copy::WA_STOPPED()).checked(Prop::bind(move || on.get())).on_change(move |v: &bool| on.set(*v))
                        )
                        .child(
                            button().label(copy::WA_SAVE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(WorkflowAutomationEvent::Save(trigger.get(), query.get(), steps.get().unwrap_or_else(|| props.steps.get().iter().map(|s| s.to_string()).collect()), on.get())))
                        )
                )
        })
    })
}
