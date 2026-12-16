//! 2415 ApplicationForm: applying for a service in three steps: who applies, what is asked, then a review of the answers and a declaration. (compose 5fb7f096)

use ely_nsh_base::{DescriptionListVariant, FormWizardVariant, RadioGroupVariant, Size, StackVariant, checkbox, description_list, form_wizard, radio_group, stack, text_area, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ApplicationForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ApplicationFormProps {
    /// The service applied for.
    #[prop(default)]
    pub service: Prop<SharedString>,
    /// Stops or numbered steps.
    #[prop(default)]
    pub variant: Prop<ApplicationFormVariant>,
    /// The fields' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`ApplicationForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ApplicationFormVariant {
    /// Stops on a rail.
    #[default]
    Stops,
    /// Numbered steps.
    Numbered,
}

/// What a [`ApplicationForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ApplicationFormEvent {
    /// The application was sent.
    #[args(name, id, kind, details)]
    Submit(String, String, u32, String),
}

/// applying for a service in three steps: who applies, what is asked, then a review of the answers and a declaration.
#[component]
pub fn ApplicationForm(props: ApplicationFormProps, cx: Scope<ApplicationFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let step = signal(0u32);
            let name = signal(SharedString::default());
            let id = signal(SharedString::default());
            let kind = signal(0u32);
            let details = signal(SharedString::default());
            let agreed = signal(false);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let nth = |s: SharedString, i: u32| ely_nsh_base::copy::part(s, i as usize);
            let fields = dynamic(move || match step.get() {
                0 => stack().variant(StackVariant::Column)
                    .child(text_field().label(copy::AF_NAME()).value(name.get()).hint(copy::AF_NAME_HINT()).size(props.size).on_change(move |v: &String| name.set(SharedString::from(v.clone()))))
                    .child(text_field().label(copy::AF_ID()).value(id.get()).placeholder(copy::AF_ID_HINT()).size(props.size).on_change(move |v: &String| id.set(SharedString::from(v.clone()))))
                    .into_element(),
                1 => stack().variant(StackVariant::Column)
                    .child(radio_group().label(copy::AF_KIND()).items(split(copy::AF_KINDS())).hints(split(copy::AF_KIND_HINTS())).value(kind.get()).variant(RadioGroupVariant::Card).size(props.size).on_change(move |i: &u32| kind.set(*i)))
                    .child(text_area().label(copy::AF_DETAILS()).value(details.get()).placeholder(copy::AF_DETAILS_HINT()).max(800).on_change(move |v: &String| details.set(SharedString::from(v.clone()))))
                    .into_element(),
                _ => stack().variant(StackVariant::Column)
                    .child(description_list().title(props.service.get()).terms(split(copy::AF_REVIEW())).details(vec![name.get(), id.get(), nth(copy::AF_KINDS(), kind.get())]).variant(DescriptionListVariant::Rows))
                    .child(checkbox().label(copy::AF_DECLARE()).hint(copy::AF_DECLARE_HINT()).checked(agreed.get()).on_change(move |v: &bool| agreed.set(*v)))
                    .into_element(),
            });
            form_wizard().steps(split(copy::AF_STEPS())).value(Prop::bind(move || step.get())).next(copy::AF_NEXT()).back(copy::AF_BACK()).finish(copy::AF_SUBMIT()).step_label(copy::AF_STEP())
                .variant(Prop::bind(move || match props.variant.get() { ApplicationFormVariant::Stops => FormWizardVariant::Stops, ApplicationFormVariant::Numbered => FormWizardVariant::Numbered }))
                .on_change(move |i: &u32| step.set(*i))
                .on_finish(move || if agreed.get() { cx.emit(ApplicationFormEvent::Submit(name.get().to_string(), id.get().to_string(), kind.get(), details.get().to_string())) })
                .child(
                    fields
                )
        })
    })
}
