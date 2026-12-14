//! 2034 MemberBenefits: what members get: each benefit with a tick and a line, those of higher tiers locked with the tier that opens them. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, CaptionVariant, HeadingVariant, IconGlyph, IconVariant, Size, StackVariant, TextVariant, button, caption, heading, icon, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MemberBenefits`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MemberBenefitsProps {
    /// The benefits.
    #[prop(default)]
    pub benefits: Prop<Vec<SharedString>>,
    /// A line on each.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// The tier each needs.
    #[prop(default)]
    pub tiers: Prop<Vec<u32>>,
    /// The member's tier.
    #[prop(default)]
    pub tier: Prop<u32>,
    /// Body or card text.
    #[prop(default)]
    pub variant: Prop<MemberBenefitsVariant>,
}

/// The looks of [`MemberBenefits`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MemberBenefitsVariant {
    /// Body text.
    #[default]
    Body,
    /// Card text.
    Card,
}

/// What a [`MemberBenefits`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MemberBenefitsEvent {
    /// A locked benefit's tier was asked for.
    #[args(tier)]
    Upgrade(u32),
}

/// what members get: each benefit with a tick and a line, those of higher tiers locked with the tier that opens them.
#[component]
pub fn MemberBenefits(props: MemberBenefitsProps, cx: Scope<MemberBenefitsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let rows = dynamic(move || { let mine = props.tier.get(); let look = match props.variant.get() { MemberBenefitsVariant::Body => TextVariant::Body, MemberBenefitsVariant::Card => TextVariant::Card };
              stack().variant(StackVariant::Column).children(props.benefits.get().into_iter().enumerate().map(move |(i, b)| { let need = props.tiers.with(|t| t.get(i).copied().unwrap_or(0)); let open = need <= mine;
                stack().variant(StackVariant::Row)
                  .child(icon().glyph(if open { IconGlyph::Check } else { IconGlyph::Close }).variant(if open { IconVariant::Accent } else { IconVariant::Muted }).size(Size::Small))
                  .child(stack().variant(StackVariant::Column).child(text().text(b).variant(look)).child(caption().text(props.details.with(|d| d.get(i).cloned().unwrap_or_default())).variant(CaptionVariant::Note)))
                  .child(if open { stack().variant(StackVariant::Row).into_element() } else {
                    button().label(SharedString::from(copy::MB_UNLOCK().replace("{tier}", &split(copy::MB_TIERS()).get(need as usize).cloned().unwrap_or_default()))).variant(ButtonVariant::Link).size(Size::Small).on_press(move || cx.emit(MemberBenefitsEvent::Upgrade(need))).into_element() }) })).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::MB_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    rows
                )
        })
    })
}
