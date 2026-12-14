//! 2013 PlayCountBadge: how often something was played: a play glyph, the count shortened to K or M in a badge, and a spark of the last weeks. (compose 91068e5b)

use ely_nsh_base::{BadgeVariant, IconGlyph, IconVariant, Size, SparklineVariant, StackVariant, badge, icon, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PlayCountBadge`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PlayCountBadgeProps {
    /// The plays.
    #[prop(default)]
    pub plays: Prop<u32>,
    /// Plays in each recent week.
    #[prop(default)]
    pub trend: Prop<Vec<f64>>,
    /// An ink or outline badge.
    #[prop(default)]
    pub variant: Prop<PlayCountBadgeVariant>,
    /// The badge size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`PlayCountBadge`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PlayCountBadgeVariant {
    /// An ink badge.
    #[default]
    Ink,
    /// An outline badge.
    Outline,
}

/// how often something was played: a play glyph, the count shortened to K or M in a badge, and a spark of the last weeks.
#[component]
pub fn PlayCountBadge(props: PlayCountBadgeProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let short = move || { let n = props.plays.get(); if n >= 1_000_000 { format!("{:.1}M", n as f64 / 1e6) } else if n >= 1_000 { format!("{:.1}K", n as f64 / 1e3) } else { n.to_string() } };
            stack().variant(StackVariant::Row)
                .child(
                    icon().glyph(IconGlyph::Play).variant(IconVariant::Muted).size(Size::Small)
                )
                .child(
                    badge().size(props.size)
                        .label(Prop::bind(move || SharedString::from(short())))
                        .announce(Prop::bind(move || SharedString::from(copy::PB_ANNOUNCE().replace("{n}", &props.plays.get().to_string()))))
                        .variant(Prop::bind(move || match props.variant.get() { PlayCountBadgeVariant::Ink => BadgeVariant::Ink, PlayCountBadgeVariant::Outline => BadgeVariant::Outline }))
                )
                .child(
                    sparkline().label(copy::PB_TREND()).values(props.trend).unit(copy::PB_UNIT()).variant(SparklineVariant::Bars).size(Size::Small)
                )
        })
    })
}
