//! 1943 ReportUserFlow: reporting a person in steps: why, what happened, whether to block them too, then send; the step track above and back and next below. (compose 514165b9)

use ely_nsh_base::{FormWizardVariant, RadioGroupVariant, TextAreaVariant, checkbox, form_wizard, radio_group, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReportUserFlow`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReportUserFlowProps {
    /// Who is reported.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Stops or numbered steps.
    #[prop(default)]
    pub variant: Prop<ReportUserFlowVariant>,
}

/// The looks of [`ReportUserFlow`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReportUserFlowVariant {
    /// Stops.
    #[default]
    Stops,
    /// Numbered steps.
    Numbered,
}

/// What a [`ReportUserFlow`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReportUserFlowEvent {
    /// The report was sent with its reason.
    #[args(reason)]
    Submit(u32),
    /// Blocking was chosen or not.
    #[args(block)]
    Block(bool),
}

/// reporting a person in steps: why, what happened, whether to block them too, then send; the step track above and back and next below.
#[component]
pub fn ReportUserFlow(props: ReportUserFlowProps, cx: Scope<ReportUserFlowEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let step = signal(0u32);
            let reason = signal(0u32);
            let fields = dynamic(move || match step.get() {
              0 => radio_group().label(SharedString::from(copy::RF_WHY().replace("{name}", &props.name.get()))).items(split(copy::RF_REASONS())).value(reason.get()).variant(RadioGroupVariant::List).on_change(move |i: &u32| reason.set(*i)).into_element(),
              1 => text_area().label(copy::RF_WHAT()).placeholder(copy::RF_WHAT_HINT()).max(500u32).variant(TextAreaVariant::Grow).into_element(),
              _ => checkbox().label(SharedString::from(copy::RF_BLOCK().replace("{name}", &props.name.get()))).hint(copy::RF_BLOCK_HINT()).on_change(move |v: &bool| cx.emit(ReportUserFlowEvent::Block(*v))).into_element() });
            form_wizard().steps(split(copy::RF_STEPS())).value(step).next(copy::RF_NEXT()).back(copy::RF_BACK()).finish(copy::RF_SEND()).step_label(copy::RF_STEP())
                .variant(Prop::bind(move || match props.variant.get() { ReportUserFlowVariant::Stops => FormWizardVariant::Stops, ReportUserFlowVariant::Numbered => FormWizardVariant::Numbered }))
                .on_change(move |i: &u32| step.set(*i))
                .on_finish(move || cx.emit(ReportUserFlowEvent::Submit(reason.get_untracked())))
                .child(
                    fields
                )
        })
    })
}
