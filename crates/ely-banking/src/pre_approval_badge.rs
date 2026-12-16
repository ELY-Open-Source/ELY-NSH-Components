//! 0567 PreApprovalBadge: a pre-approval stamp: how much it covers in a window, a countdown to when it lapses, what it means behind a hint key. (compose e926d1c2)

use ely_nsh_base::{BadgeVariant, CountdownVariant, MonoReadoutVariant, Size, StackVariant, TooltipVariant, badge, countdown, mono_readout, stack, tooltip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PreApprovalBadge`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PreApprovalBadgeProps {
    /// The pre-approved amount, as the caller writes it.
    #[prop(default)]
    pub amount: Prop<SharedString>,
    /// When it lapses, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub expires: Prop<f64>,
    /// Accent or ink stamp.
    #[prop(default)]
    pub variant: Prop<PreApprovalBadgeVariant>,
    /// The stamp's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`PreApprovalBadge`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PreApprovalBadgeVariant {
    /// An accent stamp.
    #[default]
    Accent,
    /// An ink stamp.
    Ink,
}

/// a pre-approval stamp: how much it covers in a window, a countdown to when it lapses, what it means behind a hint key.
#[component]
pub fn PreApprovalBadge(props: PreApprovalBadgeProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    badge().label(copy::PA_STAMP()).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { PreApprovalBadgeVariant::Accent => BadgeVariant::Accent, PreApprovalBadgeVariant::Ink => BadgeVariant::Ink }))
                )
                .child(
                    mono_readout().label(copy::PA_UP_TO()).value(props.amount).places(10).variant(MonoReadoutVariant::Frame).size(props.size)
                )
                .child(
                    countdown().label(copy::PA_LAPSES()).target(props.expires).units(split(copy::PA_UNITS())).done(copy::PA_LAPSED()).variant(CountdownVariant::Inline).size(Size::Small)
                )
                .child(
                    tooltip().label(copy::PA_WHAT()).text(copy::PA_WHAT_BODY()).variant(TooltipVariant::Ink).size(Size::Small)
                )
        })
    })
}
