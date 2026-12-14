//! 0651 ReturnRequestWizard: returning items in four steps: tick the items, give the reason, pick how they go back, check it over and send. (compose bb3b4726)

use ely_nsh_base::{DescriptionListVariant, FormWizardVariant, RadioGroupVariant, StackVariant, checkbox_group, description_list, form_wizard, radio_group, stack, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReturnRequestWizard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReturnRequestWizardProps {
    /// The order's items.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// Stops or numbered stops.
    #[prop(default)]
    pub variant: Prop<ReturnRequestWizardVariant>,
}

/// The looks of [`ReturnRequestWizard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReturnRequestWizardVariant {
    /// Plain stops.
    #[default]
    Stops,
    /// Numbered stops.
    Numbered,
}

/// What a [`ReturnRequestWizard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReturnRequestWizardEvent {
    /// The return was sent: reason, method, note, then the items.
    #[args(request)]
    Submit(Vec<String>),
}

/// returning items in four steps: tick the items, give the reason, pick how they go back, check it over and send.
#[component]
pub fn ReturnRequestWizard(props: ReturnRequestWizardProps, cx: Scope<ReturnRequestWizardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let step = signal(0u32);
            let picked = signal(Vec::<String>::new());
            let reason = signal(0u32);
            let method = signal(0u32);
            let note = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let nth = |s: SharedString, i: u32| ely_nsh_base::copy::part(s, i as usize);
            let page = dynamic(move || match step.get() {
                0 => checkbox_group().label(copy::RW_ITEMS()).items(props.items.get()).value(picked.get().into_iter().map(SharedString::from).collect::<Vec<_>>())
                    .on_change(move |v: &Vec<String>| picked.set(v.clone())).into_element(),
                1 => stack().variant(StackVariant::Column)
                    .child(radio_group().label(copy::RW_REASON()).items(split(copy::RW_REASONS())).value(reason.get()).on_change(move |i: &u32| reason.set(*i)))
                    .child(text_area().label(copy::RW_NOTE()).placeholder(copy::RW_NOTE_HINT()).max(400).value(note.get()).on_change(move |v: &String| note.set(v.clone())))
                    .into_element(),
                2 => radio_group().label(copy::RW_METHOD()).items(split(copy::RW_METHODS())).hints(split(copy::RW_METHOD_HINTS())).value(method.get()).variant(RadioGroupVariant::Card)
                    .on_change(move |i: &u32| method.set(*i)).into_element(),
                _ => description_list().title(copy::RW_REVIEW()).terms(split(copy::RW_TERMS())).variant(DescriptionListVariant::Rows)
                    .details(vec![SharedString::from(picked.get().join(", ")), nth(copy::RW_REASONS(), reason.get()), nth(copy::RW_METHODS(), method.get())]).into_element(),
            });
            form_wizard().steps(split(copy::RW_STEPS())).value(Prop::bind(move || step.get())).next(copy::RW_NEXT()).back(copy::RW_BACK()).finish(copy::RW_SEND()).step_label(copy::RW_STEP())
                .variant(Prop::bind(move || match props.variant.get() { ReturnRequestWizardVariant::Stops => FormWizardVariant::Stops, ReturnRequestWizardVariant::Numbered => FormWizardVariant::Numbered }))
                .on_change(move |i: &u32| step.set(*i))
                .on_finish(move || cx.emit(ReturnRequestWizardEvent::Submit([nth(copy::RW_REASONS(), reason.get()).to_string(), nth(copy::RW_METHODS(), method.get()).to_string(), note.get()].into_iter().chain(picked.get()).collect())))
                .child(page)
        })
    })
}
