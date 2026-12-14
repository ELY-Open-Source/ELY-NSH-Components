//! 1891 VerifiedBadge: a verified mark beside a name: the tick and its kind, with a hint that says who confirmed it and when. (compose 514165b9)

use ely_nsh_base::{IconGlyph, IconVariant, Size, StackVariant, TooltipVariant, icon, stack, tooltip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VerifiedBadge`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VerifiedBadgeProps {
    /// What was confirmed: 0 a person, 1 a business, 2 a public body.
    #[prop(default)]
    pub kind: Prop<u32>,
    /// When it was confirmed.
    #[prop(default)]
    pub since: Prop<SharedString>,
    /// An ink or hairline hint.
    #[prop(default)]
    pub variant: Prop<VerifiedBadgeVariant>,
    /// The mark's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`VerifiedBadge`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VerifiedBadgeVariant {
    /// An ink hint.
    #[default]
    Ink,
    /// A hairline hint.
    Outline,
}

/// a verified mark beside a name: the tick and its kind, with a hint that says who confirmed it and when.
#[component]
pub fn VerifiedBadge(props: VerifiedBadgeProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Row)
                .child(
                    icon().glyph(IconGlyph::Check).label(copy::VB_SAY()).variant(IconVariant::Accent).size(props.size)
                )
                .child(
                    tooltip().size(props.size)
                        .label(Prop::bind(move || SharedString::from(ely_nsh_base::copy::parts(copy::VB_KINDS()).into_iter().nth(props.kind.get().min(2) as usize).unwrap_or_default())))
                        .text(Prop::bind(move || SharedString::from(copy::VB_HINT().replace("{date}", &props.since.get()))))
                        .variant(Prop::bind(move || match props.variant.get() { VerifiedBadgeVariant::Ink => TooltipVariant::Ink, VerifiedBadgeVariant::Outline => TooltipVariant::Outline }))
                )
        })
    })
}
