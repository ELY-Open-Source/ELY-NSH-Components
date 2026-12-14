//! 0448 RestrictedListBadge: a restricted instrument marked by a live badge and stop icon, the restriction's reason on its tooltip. (compose b5d59089)

use ely_nsh_base::{BadgeVariant, IconGlyph, IconVariant, Size, StackVariant, badge, icon, stack, tooltip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RestrictedListBadge`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RestrictedListBadgeProps {
    /// Why it is restricted.
    #[prop(default)]
    pub reason: Prop<SharedString>,
    /// Live or ink badge.
    #[prop(default)]
    pub variant: Prop<RestrictedListBadgeVariant>,
    /// The badge's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`RestrictedListBadge`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RestrictedListBadgeVariant {
    /// A pulsing badge.
    #[default]
    Live,
    /// A solid badge.
    Ink,
}

/// a restricted instrument marked by a live badge and stop icon, the restriction's reason on its tooltip.
#[component]
pub fn RestrictedListBadge(props: RestrictedListBadgeProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Row).size(props.size)
                .child(
                    icon().glyph(IconGlyph::Stop).variant(IconVariant::Accent).size(props.size)
                )
                .child(
                    badge().label(copy::RL_LABEL()).announce(props.reason).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { RestrictedListBadgeVariant::Live => BadgeVariant::Live, RestrictedListBadgeVariant::Ink => BadgeVariant::Ink }))
                )
                .child(
                    tooltip().label(copy::RL_WHY()).text(props.reason).size(props.size)
                )
        })
    })
}
