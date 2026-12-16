//! 1783 PassPlans: ride passes side by side: each plan's price, rides and minutes in rows, the best value tagged, and the plan picked. (compose cd2e5442)

use ely_nsh_base::{CaptionVariant, ComparisonVariant, HeadingVariant, StackVariant, caption, comparison, heading, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PassPlans`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PassPlansProps {
    /// The plans.
    #[prop(default)]
    pub plans: Prop<Vec<SharedString>>,
    /// One row per feature, one cell per plan.
    #[prop(default)]
    pub values: Prop<Vec<Vec<SharedString>>>,
    /// The plan tagged best value.
    #[prop(default)]
    pub pick: Prop<u32>,
    /// A table or columns.
    #[prop(default)]
    pub variant: Prop<PassPlansVariant>,
}

/// The looks of [`PassPlans`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PassPlansVariant {
    /// A table.
    #[default]
    Table,
    /// Columns.
    Columns,
}

/// What a [`PassPlans`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PassPlansEvent {
    /// A plan was picked.
    #[args(plan)]
    Select(u32),
}

/// ride passes side by side: each plan's price, rides and minutes in rows, the best value tagged, and the plan picked.
#[component]
pub fn PassPlans(props: PassPlansProps, cx: Scope<PassPlansEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::PP_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    comparison().label(copy::PP_LABEL()).products(props.plans).features(split(copy::PP_FEATURES())).values(props.values).recommended(copy::PP_BEST()).pick(props.pick)
                        .variant(Prop::bind(move || match props.variant.get() { PassPlansVariant::Table => ComparisonVariant::Table, PassPlansVariant::Columns => ComparisonVariant::Columns }))
                        .on_select(move |i: &u32| cx.emit(PassPlansEvent::Select(*i)))
                )
                .child(
                    caption().text(copy::PP_NOTE()).variant(CaptionVariant::Note)
                )
        })
    })
}
