//! 2378 RatePlanCompare: rate plans side by side: each plan's rates and fees, the one that would cost least marked, and a plan to switch to. (compose df1b3680)

use ely_nsh_base::{ComparisonVariant, HeadingVariant, StackVariant, comparison, heading, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RatePlanCompare`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RatePlanCompareProps {
    /// The plans.
    #[prop(default)]
    pub plans: Prop<Vec<SharedString>>,
    /// Each feature's value on each plan.
    #[prop(default)]
    pub values: Prop<Vec<Vec<SharedString>>>,
    /// The plan that would cost least.
    #[prop(default)]
    pub best: Prop<u32>,
    /// A table or columns.
    #[prop(default)]
    pub variant: Prop<RatePlanCompareVariant>,
}

/// The looks of [`RatePlanCompare`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RatePlanCompareVariant {
    /// A table.
    #[default]
    Table,
    /// Columns.
    Columns,
}

/// What a [`RatePlanCompare`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RatePlanCompareEvent {
    /// A plan was picked.
    #[args(plan)]
    Switch(u32),
}

/// rate plans side by side: each plan's rates and fees, the one that would cost least marked, and a plan to switch to.
#[component]
pub fn RatePlanCompare(props: RatePlanCompareProps, cx: Scope<RatePlanCompareEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::RP_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    comparison().label(copy::RP_PLANS()).products(props.plans).features(split(copy::RP_FEATURES())).values(props.values).recommended(copy::RP_BEST()).pick(props.best)
                        .variant(Prop::bind(move || match props.variant.get() { RatePlanCompareVariant::Table => ComparisonVariant::Table, RatePlanCompareVariant::Columns => ComparisonVariant::Columns }))
                        .on_select(move |i: &u32| cx.emit(RatePlanCompareEvent::Switch(*i)))
                )
        })
    })
}
