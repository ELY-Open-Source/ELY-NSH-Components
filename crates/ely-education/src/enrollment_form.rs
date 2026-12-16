//! 1008 EnrollmentForm: enrolling a new student in four steps: the student's details, the guardian's, the programme and start date, then a review with a consent tick before it is sent. (compose 06b0671c)

use ely_nsh_base::{DescriptionListVariant, FormWizardVariant, RadioGroupVariant, StackVariant, checkbox, date_picker, description_list, form_wizard, masked_input, radio_group, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EnrollmentForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EnrollmentFormProps {
    /// The programmes on offer.
    #[prop(default)]
    pub programmes: Prop<Vec<SharedString>>,
    /// Stops or numbered steps.
    #[prop(default)]
    pub variant: Prop<EnrollmentFormVariant>,
}

/// The looks of [`EnrollmentForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EnrollmentFormVariant {
    /// Stops on a rail.
    #[default]
    Stops,
    /// Numbered steps.
    Numbered,
}

/// What a [`EnrollmentForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EnrollmentFormEvent {
    /// The enrolment was sent.
    #[args(student, guardian, programme, start)]
    Submit(String, String, u32, String),
}

/// enrolling a new student in four steps: the student's details, the guardian's, the programme and start date, then a review with a consent tick before it is sent.
#[component]
pub fn EnrollmentForm(props: EnrollmentFormProps, cx: Scope<EnrollmentFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let step = signal(0u32);
            let student = signal(String::new());
            let born = signal(String::new());
            let guardian = signal(String::new());
            let phone = signal(String::new());
            let programme = signal(0u32);
            let start = signal(String::new());
            let agreed = signal(false);
            let fields = dynamic(move || match step.get() {
                0 => stack().variant(StackVariant::Column)
                    .child(text_field().label(copy::EF_STUDENT()).value(SharedString::from(student.get())).on_change(move |v: &String| student.set(v.clone())))
                    .child(date_picker().label(copy::EF_BORN()).value(SharedString::from(born.get())).keys(split(copy::EF_DATE_KEYS())).weekdays(split(copy::EF_WEEKDAYS())).months(split(copy::EF_MONTHS())).on_change(move |v: &String| born.set(v.clone())))
                    .into_element(),
                1 => stack().variant(StackVariant::Column)
                    .child(text_field().label(copy::EF_GUARDIAN()).value(SharedString::from(guardian.get())).on_change(move |v: &String| guardian.set(v.clone())))
                    .child(masked_input().label(copy::EF_PHONE()).value(SharedString::from(phone.get())).mask(copy::EF_PHONE_MASK()).on_change(move |v: &String| phone.set(v.clone())))
                    .into_element(),
                2 => stack().variant(StackVariant::Column)
                    .child(radio_group().label(copy::EF_PROGRAMME()).items(props.programmes.get()).value(programme.get()).variant(RadioGroupVariant::Card).on_change(move |i: &u32| programme.set(*i)))
                    .child(date_picker().label(copy::EF_START()).value(SharedString::from(start.get())).keys(split(copy::EF_DATE_KEYS())).weekdays(split(copy::EF_WEEKDAYS())).months(split(copy::EF_MONTHS())).on_change(move |v: &String| start.set(v.clone())))
                    .into_element(),
                _ => stack().variant(StackVariant::Column)
                    .child(description_list().title(copy::EF_REVIEW()).terms(split(copy::EF_REVIEW_NAMES())).variant(DescriptionListVariant::Rows)
                        .details(vec![student.get().into(), born.get().into(), guardian.get().into(), phone.get().into(), props.programmes.with(|p| p.get(programme.get() as usize).cloned().unwrap_or_default()), start.get().into()]))
                    .child(checkbox().label(copy::EF_CONSENT()).hint(copy::EF_CONSENT_HINT()).checked(agreed.get()).on_change(move |v: &bool| agreed.set(*v)))
                    .into_element(),
            });
            form_wizard().steps(split(copy::EF_STEPS())).value(Prop::bind(move || step.get())).next(copy::EF_NEXT()).back(copy::EF_BACK()).finish(copy::EF_SEND()).step_label(copy::EF_STEP())
                .variant(Prop::bind(move || match props.variant.get() { EnrollmentFormVariant::Stops => FormWizardVariant::Stops, EnrollmentFormVariant::Numbered => FormWizardVariant::Numbered }))
                .on_change(move |i: &u32| step.set(*i))
                .on_finish(move || if agreed.get() { cx.emit(EnrollmentFormEvent::Submit(student.get(), guardian.get(), programme.get(), start.get())) })
                .child(
                    fields
                )
        })
    })
}
