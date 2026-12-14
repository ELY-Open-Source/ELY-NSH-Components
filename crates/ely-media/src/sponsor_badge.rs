//! 2040 SponsorBadge: a sponsor's mark by a name: a badge for how long they have backed the creator, its card on hover with the tier and months. (compose 91068e5b)

use ely_nsh_base::{BadgeVariant, HoverCardVariant, Size, StackVariant, badge, hover_card, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SponsorBadge`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SponsorBadgeProps {
    /// The sponsor.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Their tier.
    #[prop(default)]
    pub tier: Prop<SharedString>,
    /// How many months they have backed.
    #[prop(default)]
    pub months: Prop<u32>,
    /// A card or compact preview.
    #[prop(default)]
    pub variant: Prop<SponsorBadgeVariant>,
}

/// The looks of [`SponsorBadge`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SponsorBadgeVariant {
    /// A card.
    #[default]
    Card,
    /// Compact.
    Compact,
}

/// a sponsor's mark by a name: a badge for how long they have backed the creator, its card on hover with the tier and months.
#[component]
pub fn SponsorBadge(props: SponsorBadgeProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let band = move || { let m = props.months.get(); if m >= 24 { 3 } else if m >= 12 { 2 } else if m >= 6 { 1 } else { 0 } };
            stack().variant(StackVariant::Row)
                .child(
                    badge().size(Size::Small)
                        .label(Prop::bind(move || split(copy::SO_BANDS()).get(band()).cloned().unwrap_or_default()))
                        .announce(Prop::bind(move || SharedString::from(copy::SO_ANNOUNCE().replace("{name}", &props.name.get()).replace("{n}", &props.months.get().to_string()))))
                        .variant(Prop::bind(move || if band() >= 2 { BadgeVariant::Accent } else { BadgeVariant::Ink }))
                )
                .child(
                    hover_card().trigger(props.name).title(props.name).subtitle(props.tier).body(copy::SO_BODY()).labels(split(copy::SO_TERMS()))
                        .values(Prop::bind(move || vec![props.tier.get(), SharedString::from(props.months.get().to_string())]))
                        .variant(Prop::bind(move || match props.variant.get() { SponsorBadgeVariant::Card => HoverCardVariant::Card, SponsorBadgeVariant::Compact => HoverCardVariant::Compact }))
                )
        })
    })
}
