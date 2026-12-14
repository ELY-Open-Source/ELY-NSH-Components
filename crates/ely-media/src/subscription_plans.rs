//! 2033 SubscriptionPlans: the plans side by side: what each includes on feature rows, the recommended one tagged, a monthly or yearly switch, and a key to choose. (compose 91068e5b)

use ely_nsh_base::{ComparisonVariant, SegmentedControlVariant, Size, StackVariant, comparison, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SubscriptionPlans`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SubscriptionPlansProps {
    /// The plans.
    #[prop(default)]
    pub plans: Prop<Vec<SharedString>>,
    /// The features compared.
    #[prop(default)]
    pub features: Prop<Vec<SharedString>>,
    /// Each feature's value on each plan.
    #[prop(default)]
    pub values: Prop<Vec<Vec<SharedString>>>,
    /// The recommended plan.
    #[prop(default)]
    pub best: Prop<u32>,
    /// A table or columns.
    #[prop(default)]
    pub variant: Prop<SubscriptionPlansVariant>,
}

/// The looks of [`SubscriptionPlans`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SubscriptionPlansVariant {
    /// Columns.
    #[default]
    Columns,
    /// A table.
    Table,
}

/// What a [`SubscriptionPlans`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SubscriptionPlansEvent {
    /// A plan was chosen.
    #[args(plan)]
    Choose(u32),
    /// The billing changed: 0 monthly, 1 yearly.
    #[args(billing)]
    Billing(u32),
}

/// the plans side by side: what each includes on feature rows, the recommended one tagged, a monthly or yearly switch, and a key to choose.
#[component]
pub fn SubscriptionPlans(props: SubscriptionPlansProps, cx: Scope<SubscriptionPlansEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let billing = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::SL_BILLING()).items(split(copy::SL_BILLINGS())).value(Prop::bind(move || billing.get())).variant(SegmentedControlVariant::Solid).size(Size::Small)
                        .on_change(move |i: &u32| { billing.set(*i); cx.emit(SubscriptionPlansEvent::Billing(*i)) })
                )
                .child(
                    comparison().label(copy::SL_LABEL()).products(props.plans).features(props.features).values(props.values).recommended(copy::SL_BEST()).pick(props.best)
                        .variant(Prop::bind(move || match props.variant.get() { SubscriptionPlansVariant::Columns => ComparisonVariant::Columns, SubscriptionPlansVariant::Table => ComparisonVariant::Table }))
                        .on_select(move |i: &u32| cx.emit(SubscriptionPlansEvent::Choose(*i)))
                )
        })
    })
}
