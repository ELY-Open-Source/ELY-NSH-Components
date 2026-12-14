//! 2047 ExclusiveContentBadge: the mark on members-only work: a lock and the tier it is for, in an ink or accent badge. (compose 91068e5b)

use ely_nsh_base::{BadgeVariant, IconGlyph, IconVariant, Size, StackVariant, badge, icon, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ExclusiveContentBadge`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ExclusiveContentBadgeProps {
    /// The tier it is for.
    #[prop(default)]
    pub tier: Prop<SharedString>,
    /// An ink or accent badge.
    #[prop(default)]
    pub variant: Prop<ExclusiveContentBadgeVariant>,
    /// The badge size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`ExclusiveContentBadge`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ExclusiveContentBadgeVariant {
    /// An ink badge.
    #[default]
    Ink,
    /// An accent badge.
    Accent,
}

/// the mark on members-only work: a lock and the tier it is for, in an ink or accent badge.
#[component]
pub fn ExclusiveContentBadge(props: ExclusiveContentBadgeProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Row)
                .child(
                    icon().glyph(IconGlyph::EyeOff).variant(IconVariant::Muted).size(Size::Small)
                )
                .child(
                    badge().size(props.size)
                        .label(Prop::bind(move || SharedString::from(copy::EX_LABEL().replace("{tier}", &props.tier.get()))))
                        .announce(Prop::bind(move || SharedString::from(copy::EX_ANNOUNCE().replace("{tier}", &props.tier.get()))))
                        .variant(Prop::bind(move || match props.variant.get() { ExclusiveContentBadgeVariant::Ink => BadgeVariant::Ink, ExclusiveContentBadgeVariant::Accent => BadgeVariant::Accent }))
                )
        })
    })
}
