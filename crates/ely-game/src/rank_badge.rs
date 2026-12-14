//! 2142 RankBadge: a competitive rank as a stamp: the tier's mark, the tier and division, and the division's steps lit. (compose d6285785)

use ely_nsh_base::{LogoVariant, SilkscreenLabelVariant, Size, StackVariant, logo, rating, silkscreen_label, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RankBadge`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RankBadgeProps {
    /// The tier: 0 iron to 6 master.
    #[prop(default)]
    pub tier: Prop<u32>,
    /// The division in the tier, 1 to 4.
    #[prop(default)]
    pub division: Prop<u32>,
    /// A stamp or a mark.
    #[prop(default)]
    pub variant: Prop<RankBadgeVariant>,
    /// The badge's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`RankBadge`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RankBadgeVariant {
    /// A stamp.
    #[default]
    Stamp,
    /// A mark.
    Mark,
}

/// a competitive rank as a stamp: the tier's mark, the tier and division, and the division's steps lit.
#[component]
pub fn RankBadge(props: RankBadgeProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let name = move || SharedString::from(ely_nsh_base::copy::parts(copy::RB_TIERS()).into_iter().nth(props.tier.get() as usize).unwrap_or_default());
            stack().variant(StackVariant::Column)
                .child(
                    logo().mark(Prop::bind(name)).label(Prop::bind(move || SharedString::from(copy::RB_SAYS().replace("{tier}", &name()).replace("{n}", &props.division.get().to_string())))).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { RankBadgeVariant::Stamp => LogoVariant::Stamp, RankBadgeVariant::Mark => LogoVariant::Mark }))
                )
                .child(
                    silkscreen_label().text(Prop::bind(move || SharedString::from(copy::RB_DIVISION().replace("{n}", &props.division.get().to_string())))).variant(SilkscreenLabelVariant::Boxed).size(Size::Small)
                )
                .child(
                    rating().label(copy::RB_STEPS()).total(4u32).value(Prop::bind(move || 5 - props.division.get().clamp(1, 4))).step(copy::RB_STEP()).disabled(true).size(Size::Small)
                )
        })
    })
}
