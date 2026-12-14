//! 2246 SamplingPlan: an acceptance sampling plan: the lot size, the inspection level and AQL to choose, and the sample size with the accept and reject numbers they give. (compose 0b56c0d9)

use ely_nsh_base::{DropdownMenuVariant, HeadingVariant, KpiStripVariant, Size, StackVariant, dropdown_menu, heading, kpi_strip, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SamplingPlan`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SamplingPlanProps {
    /// The lot size.
    #[prop(default)]
    pub lot: Prop<u32>,
    /// The sample size.
    #[prop(default)]
    pub sample: Prop<u32>,
    /// Accept with this many defects or fewer.
    #[prop(default)]
    pub accept: Prop<u32>,
    /// Reject with this many defects or more.
    #[prop(default)]
    pub reject: Prop<u32>,
    /// The inspection level.
    #[prop(default)]
    pub level: Prop<u32>,
    /// The AQL chosen.
    #[prop(default)]
    pub aql: Prop<u32>,
    /// Strip or ink figures.
    #[prop(default)]
    pub variant: Prop<SamplingPlanVariant>,
}

/// The looks of [`SamplingPlan`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SamplingPlanVariant {
    /// A strip.
    #[default]
    Strip,
    /// Ink.
    Ink,
}

/// What a [`SamplingPlan`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SamplingPlanEvent {
    /// The level changed.
    #[args(level)]
    Level(u32),
    /// The AQL changed.
    #[args(aql)]
    Aql(u32),
}

/// an acceptance sampling plan: the lot size, the inspection level and AQL to choose, and the sample size with the accept and reject numbers they give.
#[component]
pub fn SamplingPlan(props: SamplingPlanProps, cx: Scope<SamplingPlanEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::SA_TITLE()).index(Prop::bind(move || SharedString::from(copy::SA_LOT().replace("{n}", &props.lot.get().to_string())))).variant(HeadingVariant::Section)
                )
                .child(
                    segmented_control().label(copy::SA_LEVEL()).items(split(copy::SA_LEVELS())).value(props.level).size(Size::Small).on_change(move |i: &u32| cx.emit(SamplingPlanEvent::Level(*i)))
                )
                .child(
                    dropdown_menu().label(copy::SA_AQL()).trigger(copy::SA_AQL()).items(split(copy::SA_AQLS())).value(props.aql).checked(copy::SA_CHECKED()).variant(DropdownMenuVariant::Field)
                        .on_change(move |i: &u32| cx.emit(SamplingPlanEvent::Aql(*i)))
                )
                .child(
                    kpi_strip().label(copy::SA_PLAN()).items(split(copy::SA_TERMS()))
                        .values(Prop::bind(move || vec![SharedString::from(props.sample.get().to_string()), SharedString::from(props.accept.get().to_string()), SharedString::from(props.reject.get().to_string())]))
                        .variant(Prop::bind(move || match props.variant.get() { SamplingPlanVariant::Strip => KpiStripVariant::Strip, SamplingPlanVariant::Ink => KpiStripVariant::Ink }))
                )
        })
    })
}
