//! 0870 TriageForm: triage at the front door: the chief complaint, pulse, blood pressure and temperature, the acuity level picked from one to five, and a key to send the patient on. (compose 7c58d73b)

use ely_nsh_base::{FormVariant, NumberFieldVariant, NumberRange, RadioGroupVariant, StackVariant, form, number_field, radio_group, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TriageForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TriageFormProps {
    /// Level rows or cards.
    #[prop(default)]
    pub variant: Prop<TriageFormVariant>,
}

/// The looks of [`TriageForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TriageFormVariant {
    /// Level cards.
    #[default]
    Card,
    /// Level rows.
    List,
}

/// What a [`TriageForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TriageFormEvent {
    /// The patient was triaged.
    #[args(level, vitals, complaint)]
    Triage(u32, Vec<f64>, String),
}

/// triage at the front door: the chief complaint, pulse, blood pressure and temperature, the acuity level picked from one to five, and a key to send the patient on.
#[component]
pub fn TriageForm(props: TriageFormProps, cx: Scope<TriageFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let complaint = signal(String::new());
            let vitals = signal(vec![0.0f64; 3]);
            let level = signal(2u32);
            let field = move |i: usize, label: SharedString, unit: SharedString, top: f64, step: f64| number_field().label(label).units(vec![SharedString::from(unit)]).range(NumberRange::new(0.0, top, step)).variant(NumberFieldVariant::Unit)
                .value(Prop::bind(move || vitals.with(|v| v[i]))).on_change(move |x: &f64| vitals.update(|v| v[i] = *x));
            form().title(copy::TF_TITLE()).submit(copy::TF_SEND()).variant(FormVariant::Sheet).on_submit(move || cx.emit(TriageFormEvent::Triage(level.get(), vitals.get(), complaint.get())))
                .child(
                    text_field().label(copy::TF_COMPLAINT()).placeholder(copy::TF_COMPLAINT_HINT()).on_change(move |v: &String| complaint.set(v.clone()))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            field(0, copy::TF_PULSE(), copy::TF_BPM(), 250.0, 1.0)
                        )
                        .child(
                            field(1, copy::TF_SYSTOLIC(), copy::TF_MMHG(), 300.0, 1.0)
                        )
                        .child(
                            field(2, copy::TF_TEMP(), copy::TF_CELSIUS(), 45.0, 0.1)
                        )
                )
                .child(
                    radio_group().label(copy::TF_LEVEL()).items(split(copy::TF_LEVELS())).hints(split(copy::TF_LEVEL_HINTS())).value(Prop::bind(move || level.get())).on_change(move |i: &u32| level.set(*i))
                        .variant(Prop::bind(move || match props.variant.get() { TriageFormVariant::Card => RadioGroupVariant::Card, TriageFormVariant::List => RadioGroupVariant::List }))
                )
        })
    })
}
