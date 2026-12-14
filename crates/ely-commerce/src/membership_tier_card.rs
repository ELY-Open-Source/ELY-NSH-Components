//! 0670 MembershipTierCard: the member's tier among the tiers as stops, a ring of how near the next one is, and the perks the current tier holds. (compose bb3b4726)

use ely_nsh_base::{ListVariant, PanelVariant, ProgressRingVariant, StepIndicatorVariant, list, panel, progress_ring, step_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MembershipTierCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MembershipTierCardProps {
    /// The tiers, lowest first.
    #[prop(default)]
    pub tiers: Prop<Vec<SharedString>>,
    /// The member's tier.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The way to the next tier, 0 to 1.
    #[prop(default)]
    pub progress: Prop<f64>,
    /// The current tier's perks.
    #[prop(default)]
    pub perks: Prop<Vec<SharedString>>,
    /// A ruled or ink panel.
    #[prop(default)]
    pub variant: Prop<MembershipTierCardVariant>,
}

/// The looks of [`MembershipTierCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MembershipTierCardVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An inverted panel.
    Ink,
}

/// the member's tier among the tiers as stops, a ring of how near the next one is, and the perks the current tier holds.
#[component]
pub fn MembershipTierCard(props: MembershipTierCardProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            panel().title(Prop::bind(move || props.tiers.with(|t| t.get(props.value.get() as usize).cloned().unwrap_or_default())))
                .variant(Prop::bind(move || match props.variant.get() { MembershipTierCardVariant::Ruled => PanelVariant::Ruled, MembershipTierCardVariant::Ink => PanelVariant::Ink }))
                .child(
                    step_indicator().items(props.tiers).value(props.value).step_label(copy::MT_STEP()).complete(copy::MT_PASSED()).current(copy::MT_HERE()).upcoming(copy::MT_AHEAD()).variant(StepIndicatorVariant::Numbered)
                )
                .child(
                    progress_ring().label(copy::MT_NEXT()).value(props.progress).format(copy::MT_FORMAT()).variant(ProgressRingVariant::Segments)
                )
                .child(
                    list().label(copy::MT_PERKS()).items(props.perks).empty(copy::MT_NO_PERKS()).variant(ListVariant::Rows)
                )
        })
    })
}
