//! 0874 LabOrderForm: ordering lab tests: the tests ticked with the tube each needs, how urgent, the clinical question for the lab, and a key to send the order once a test is ticked. (compose 7c58d73b)

use ely_nsh_base::{CheckboxGroupVariant, checkbox_group, form, segmented_control, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LabOrderForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LabOrderFormProps {
    /// The tests and panels.
    #[prop(default)]
    pub tests: Prop<Vec<SharedString>>,
    /// The tube each needs.
    #[prop(default)]
    pub tubes: Prop<Vec<SharedString>>,
    /// Test rows or cards.
    #[prop(default)]
    pub variant: Prop<LabOrderFormVariant>,
}

/// The looks of [`LabOrderForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LabOrderFormVariant {
    /// Test rows.
    #[default]
    List,
    /// Test cards.
    Card,
}

/// What a [`LabOrderForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LabOrderFormEvent {
    /// The order was sent.
    #[args(tests, priority, question)]
    Order(Vec<String>, u32, String),
}

/// ordering lab tests: the tests ticked with the tube each needs, how urgent, the clinical question for the lab, and a key to send the order once a test is ticked.
#[component]
pub fn LabOrderForm(props: LabOrderFormProps, cx: Scope<LabOrderFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let picked = signal(Vec::<String>::new());
            let priority = signal(0u32);
            let question = signal(String::new());
            form().title(copy::LO_TITLE()).submit(copy::LO_SEND()).invalid(Prop::bind(move || picked.with(|p| p.is_empty()))).message(Prop::bind(move || SharedString::from(if picked.with(|p| p.is_empty()) { copy::LO_PICK_ONE() } else { SharedString::default() })))
                .on_submit(move || { if picked.with(|p| !p.is_empty()) { cx.emit(LabOrderFormEvent::Order(picked.get(), priority.get(), question.get())) } })
                .child(
                    checkbox_group().label(copy::LO_TESTS()).items(props.tests).hints(props.tubes).on_change(move |v: &Vec<String>| picked.set(v.clone()))
                        .variant(Prop::bind(move || match props.variant.get() { LabOrderFormVariant::List => CheckboxGroupVariant::List, LabOrderFormVariant::Card => CheckboxGroupVariant::Card }))
                )
                .child(
                    segmented_control().label(copy::LO_PRIORITY()).items(split(copy::LO_PRIORITIES())).value(Prop::bind(move || priority.get())).on_change(move |i: &u32| priority.set(*i))
                )
                .child(
                    text_area().label(copy::LO_QUESTION()).placeholder(copy::LO_QUESTION_HINT()).max(300).on_change(move |v: &String| question.set(v.clone()))
                )
        })
    })
}
