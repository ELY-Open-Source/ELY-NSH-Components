//! 2520 SocialBenefits: the benefits a household can claim: the benefits side by side by amount, who qualifies and how to apply, the best fit marked, and a note on documents. (compose 13cd6e1b)

use ely_nsh_base::{CalloutVariant, ComparisonVariant, StackVariant, callout, comparison, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SocialBenefits`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SocialBenefitsProps {
    /// The benefits.
    #[prop(default)]
    pub benefits: Prop<Vec<SharedString>>,
    /// The rows compared.
    #[prop(default)]
    pub features: Prop<Vec<SharedString>>,
    /// The cells: one row per feature, one text per benefit.
    #[prop(default)]
    pub values: Prop<Vec<Vec<SharedString>>>,
    /// The best fit for this household.
    #[prop(default)]
    pub pick: Prop<u32>,
    /// A table or columns.
    #[prop(default)]
    pub variant: Prop<SocialBenefitsVariant>,
}

/// The looks of [`SocialBenefits`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SocialBenefitsVariant {
    /// A table.
    #[default]
    Table,
    /// Columns.
    Columns,
}

/// What a [`SocialBenefits`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SocialBenefitsEvent {
    /// A benefit was chosen.
    #[args(benefit)]
    Select(u32),
}

/// the benefits a household can claim: the benefits side by side by amount, who qualifies and how to apply, the best fit marked, and a note on documents.
#[component]
pub fn SocialBenefits(props: SocialBenefitsProps, cx: Scope<SocialBenefitsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    comparison().label(copy::SB_TITLE()).products(props.benefits).features(props.features).values(props.values).recommended(copy::SB_BEST()).pick(props.pick)
                        .variant(Prop::bind(move || match props.variant.get() { SocialBenefitsVariant::Table => ComparisonVariant::Table, SocialBenefitsVariant::Columns => ComparisonVariant::Columns }))
                        .on_select(move |i: &u32| cx.emit(SocialBenefitsEvent::Select(*i)))
                )
                .child(
                    callout().title(copy::SB_NOTE()).body(copy::SB_NOTE_BODY()).variant(CalloutVariant::Note)
                )
        })
    })
}
