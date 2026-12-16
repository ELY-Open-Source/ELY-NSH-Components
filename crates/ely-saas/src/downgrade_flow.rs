//! 1106 DowngradeFlow: moving to a smaller plan in steps: the plan to move to, what will stop working, then a tick to accept before it takes effect at the period's end. (compose ffc44666)

use ely_nsh_base::{CalloutVariant, FormWizardVariant, Size, StackVariant, callout, checkbox, form_wizard, list, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DowngradeFlow`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DowngradeFlowProps {
    /// The plans below the current one.
    #[prop(default)]
    pub plans: Prop<Vec<SharedString>>,
    /// What stops working on the smaller plan.
    #[prop(default)]
    pub losses: Prop<Vec<SharedString>>,
    /// When the change takes effect.
    #[prop(default)]
    pub ends: Prop<SharedString>,
    /// Stops or numbered steps.
    #[prop(default)]
    pub variant: Prop<DowngradeFlowVariant>,
}

/// The looks of [`DowngradeFlow`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DowngradeFlowVariant {
    /// Stops on a rail.
    #[default]
    Stops,
    /// Numbered steps.
    Numbered,
}

/// What a [`DowngradeFlow`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DowngradeFlowEvent {
    /// The downgrade was confirmed.
    #[args(plan)]
    Downgrade(u32),
}

/// moving to a smaller plan in steps: the plan to move to, what will stop working, then a tick to accept before it takes effect at the period's end.
#[component]
pub fn DowngradeFlow(props: DowngradeFlowProps, cx: Scope<DowngradeFlowEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let step = signal(0u32);
            let pick = signal(0u32);
            let agreed = signal(false);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let fields = dynamic(move || match step.get() {
                0 => radio_group().label(copy::DF_PLAN()).items(props.plans.get()).value(pick.get()).size(Size::Small).on_change(move |i: &u32| pick.set(*i)).into_element(),
                1 => stack().variant(StackVariant::Column)
                    .child(callout().title(copy::DF_LOSE()).body(SharedString::from(copy::DF_LOSE_BODY().replace("{date}", &props.ends.get()))).variant(CalloutVariant::Warning))
                    .child(list().label(copy::DF_LOSSES()).items(props.losses.get()).size(Size::Small))
                    .into_element(),
                _ => checkbox().label(copy::DF_AGREE()).hint(SharedString::from(copy::DF_AGREE_HINT().replace("{date}", &props.ends.get()))).checked(agreed.get()).on_change(move |v: &bool| agreed.set(*v)).into_element(),
            });
            form_wizard().steps(split(copy::DF_STEPS())).value(Prop::bind(move || step.get())).next(copy::DF_NEXT()).back(copy::DF_BACK()).finish(copy::DF_FINISH()).step_label(copy::DF_STEP())
                .variant(Prop::bind(move || match props.variant.get() { DowngradeFlowVariant::Stops => FormWizardVariant::Stops, DowngradeFlowVariant::Numbered => FormWizardVariant::Numbered }))
                .on_change(move |i: &u32| step.set(*i))
                .on_finish(move || { if agreed.get() { cx.emit(DowngradeFlowEvent::Downgrade(pick.get())) } })
                .child(
                    fields
                )
        })
    })
}
