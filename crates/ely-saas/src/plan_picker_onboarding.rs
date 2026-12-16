//! 1062 PlanPickerOnboarding: choosing a plan while signing up: monthly or yearly billing, the plans side by side feature by feature with one marked best, and a way to stay free. (compose ffc44666)

use ely_nsh_base::{ButtonVariant, ComparisonVariant, Size, StackVariant, button, comparison, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PlanPickerOnboarding`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PlanPickerOnboardingProps {
    /// The plans.
    #[prop(default)]
    pub plans: Prop<Vec<SharedString>>,
    /// The features compared, one row each.
    #[prop(default)]
    pub features: Prop<Vec<SharedString>>,
    /// The cells: one row per feature, one text per plan.
    #[prop(default)]
    pub values: Prop<Vec<Vec<SharedString>>>,
    /// The plan marked best.
    #[prop(default)]
    pub best: Prop<u32>,
    /// A table or columns.
    #[prop(default)]
    pub variant: Prop<PlanPickerOnboardingVariant>,
}

/// The looks of [`PlanPickerOnboarding`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PlanPickerOnboardingVariant {
    /// A table.
    #[default]
    Table,
    /// Columns.
    Columns,
}

/// What a [`PlanPickerOnboarding`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PlanPickerOnboardingEvent {
    /// A plan was picked with monthly (0) or yearly (1) billing.
    #[args(plan, cycle)]
    Pick(u32, u32),
    /// Staying on the free plan was asked for.
    Free,
}

/// choosing a plan while signing up: monthly or yearly billing, the plans side by side feature by feature with one marked best, and a way to stay free.
#[component]
pub fn PlanPickerOnboarding(props: PlanPickerOnboardingProps, cx: Scope<PlanPickerOnboardingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let cycle = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::PP_CYCLE()).items(split(copy::PP_CYCLES())).value(Prop::bind(move || cycle.get())).size(Size::Small).on_change(move |i: &u32| cycle.set(*i))
                )
                .child(
                    comparison().label(copy::PP_LABEL()).products(props.plans).features(props.features).values(props.values).recommended(copy::PP_BEST()).pick(props.best)
                        .variant(Prop::bind(move || match props.variant.get() { PlanPickerOnboardingVariant::Table => ComparisonVariant::Table, PlanPickerOnboardingVariant::Columns => ComparisonVariant::Columns }))
                        .on_select(move |i: &u32| cx.emit(PlanPickerOnboardingEvent::Pick(*i, cycle.get())))
                )
                .child(
                    button().label(copy::PP_FREE()).variant(ButtonVariant::Link).on_press(move || cx.emit(PlanPickerOnboardingEvent::Free))
                )
        })
    })
}
