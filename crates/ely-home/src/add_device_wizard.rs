//! 1596 AddDeviceWizard: adding a device step by step: pick the kind, put it in pairing mode, find it, name it, with what to do on each step. (compose 7fde77d6)

use ely_nsh_base::{FormWizardVariant, TextVariant, form_wizard, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AddDeviceWizard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AddDeviceWizardProps {
    /// The step: 0 kind, 1 pairing mode, 2 search, 3 name.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Stops or numbered steps.
    #[prop(default)]
    pub variant: Prop<AddDeviceWizardVariant>,
}

/// The looks of [`AddDeviceWizard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AddDeviceWizardVariant {
    /// Stops.
    #[default]
    Stops,
    /// Numbered steps.
    Numbered,
}

/// What a [`AddDeviceWizard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AddDeviceWizardEvent {
    /// Back or next moved to this step.
    #[args(step)]
    Step(u32),
    /// The device was added.
    Finish,
}

/// adding a device step by step: pick the kind, put it in pairing mode, find it, name it, with what to do on each step.
#[component]
pub fn AddDeviceWizard(props: AddDeviceWizardProps, cx: Scope<AddDeviceWizardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let step = signal(props.value.get_untracked());
            effect(move || step.set(props.value.get()));
            form_wizard().steps(split(copy::WZ_STEPS())).value(Prop::bind(move || step.get())).next(copy::WZ_NEXT()).back(copy::WZ_BACK()).finish(copy::WZ_FINISH()).step_label(copy::WZ_STEP())
                .variant(Prop::bind(move || match props.variant.get() { AddDeviceWizardVariant::Stops => FormWizardVariant::Stops, AddDeviceWizardVariant::Numbered => FormWizardVariant::Numbered }))
                .on_change(move |i: &u32| { step.set(*i); cx.emit(AddDeviceWizardEvent::Step(*i)) })
                .on_finish(move || cx.emit(AddDeviceWizardEvent::Finish))
                .child(
                    text().text(Prop::bind(move || SharedString::from(ely_nsh_base::copy::parts(copy::WZ_HINTS()).into_iter().nth(step.get() as usize).unwrap_or_default()))).variant(TextVariant::Body)
                )
        })
    })
}
