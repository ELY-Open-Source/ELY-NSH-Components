//! 0831 SymptomChecker: a symptom check in steps: the symptoms picked as chips, how long they have lasted, how bad they are, then advice on where to seek care that rises with severity. (compose 7c58d73b)

use ely_nsh_base::{CalloutVariant, FormWizardVariant, callout, chip_select, form_wizard, radio_group, rating};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SymptomChecker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SymptomCheckerProps {
    /// The symptoms to pick from.
    #[prop(default)]
    pub symptoms: Prop<Vec<SharedString>>,
    /// Stop or numbered steps.
    #[prop(default)]
    pub variant: Prop<SymptomCheckerVariant>,
}

/// The looks of [`SymptomChecker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SymptomCheckerVariant {
    /// Stops.
    #[default]
    Stops,
    /// Numbered steps.
    Numbered,
}

/// What a [`SymptomChecker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SymptomCheckerEvent {
    /// The check was finished.
    #[args(symptoms, duration, severity)]
    Finish(Vec<String>, u32, u32),
}

/// a symptom check in steps: the symptoms picked as chips, how long they have lasted, how bad they are, then advice on where to seek care that rises with severity.
#[component]
pub fn SymptomChecker(props: SymptomCheckerProps, cx: Scope<SymptomCheckerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let step = signal(0u32);
            let picked = signal(Vec::<String>::new());
            let lasted = signal(0u32);
            let level = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let advice = move || if level.get() >= 4 { 2usize } else if level.get() >= 2 || lasted.get() >= 2 { 1 } else { 0 };
            let page = dynamic(move || match step.get() {
                0 => chip_select().label(copy::SC_PICK()).items(props.symptoms.get()).value(picked.with(|p| p.iter().map(|x| SharedString::from(x.clone())).collect::<Vec<_>>())).on_change(move |v: &Vec<String>| picked.set(v.clone())).into_element(),
                1 => radio_group().label(copy::SC_HOW_LONG()).items(split(copy::SC_DURATIONS())).value(lasted.get()).on_change(move |i: &u32| lasted.set(*i)).into_element(),
                2 => rating().label(copy::SC_HOW_BAD()).value(level.get()).total(5).step(copy::SC_STEP()).format(copy::SC_SCALE()).on_change(move |n: &u32| level.set(*n)).into_element(),
                _ => callout().title(split(copy::SC_ADVICE())[advice()].clone()).body(split(copy::SC_ADVICE_BODY())[advice()].clone()).variant(if advice() == 2 { CalloutVariant::Warning } else { CalloutVariant::Note }).into_element(),
            });
            form_wizard().steps(split(copy::SC_STEPS())).value(Prop::bind(move || step.get())).next(copy::SC_NEXT()).back(copy::SC_BACK()).finish(copy::SC_FINISH()).step_label(copy::SC_STEP_LABEL())
                .variant(Prop::bind(move || match props.variant.get() { SymptomCheckerVariant::Stops => FormWizardVariant::Stops, SymptomCheckerVariant::Numbered => FormWizardVariant::Numbered }))
                .on_change(move |i: &u32| step.set(*i))
                .on_finish(move || cx.emit(SymptomCheckerEvent::Finish(picked.get(), lasted.get(), level.get())))
                .child(
                    page
                )
        })
    })
}
