//! 2391 VppEnrollment: joining a virtual power plant: the steps to join, the devices to put in with what each earns, consent to be controlled, and a key to join. (compose df1b3680)

use ely_nsh_base::{ButtonVariant, CheckboxGroupVariant, StackVariant, StepIndicatorVariant, button, checkbox, checkbox_group, stack, step_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VppEnrollment`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VppEnrollmentProps {
    /// The devices that can join.
    #[prop(default)]
    pub devices: Prop<Vec<SharedString>>,
    /// What each device earns a year.
    #[prop(default)]
    pub earnings: Prop<Vec<SharedString>>,
    /// The step reached.
    #[prop(default)]
    pub step: Prop<u32>,
    /// Stops or numbers.
    #[prop(default)]
    pub variant: Prop<VppEnrollmentVariant>,
}

/// The looks of [`VppEnrollment`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VppEnrollmentVariant {
    /// Stops.
    #[default]
    Stops,
    /// Numbers.
    Numbered,
}

/// What a [`VppEnrollment`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VppEnrollmentEvent {
    /// The devices joined.
    #[args(devices)]
    Join(Vec<String>),
}

/// joining a virtual power plant: the steps to join, the devices to put in with what each earns, consent to be controlled, and a key to join.
#[component]
pub fn VppEnrollment(props: VppEnrollmentProps, cx: Scope<VppEnrollmentEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let picked = signal(Vec::<SharedString>::new());
            let agreed = signal(false);
            stack().variant(StackVariant::Column)
                .child(
                    step_indicator().items(split(copy::VE_STEPS())).value(props.step).step_label(copy::VE_STEP()).complete(copy::VE_COMPLETE()).current(copy::VE_CURRENT()).upcoming(copy::VE_UPCOMING())
                        .variant(Prop::bind(move || match props.variant.get() { VppEnrollmentVariant::Stops => StepIndicatorVariant::Stops, VppEnrollmentVariant::Numbered => StepIndicatorVariant::Numbered }))
                )
                .child(
                    checkbox_group().label(copy::VE_DEVICES()).items(props.devices).meta(props.earnings).value(Prop::bind(move || picked.get())).variant(CheckboxGroupVariant::Card)
                        .on_change(move |v: &Vec<String>| picked.set(v.iter().map(|s| SharedString::from(s.clone())).collect()))
                )
                .child(
                    checkbox().label(copy::VE_CONSENT()).hint(copy::VE_CONSENT_HINT()).checked(Prop::bind(move || agreed.get())).on_change(move |b: &bool| agreed.set(*b))
                )
                .child(
                    button().label(copy::VE_JOIN()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || !agreed.get() || picked.with(|p| p.is_empty())))
                        .on_press(move || cx.emit(VppEnrollmentEvent::Join(picked.get_untracked().iter().map(|s| s.to_string()).collect())))
                )
        })
    })
}
