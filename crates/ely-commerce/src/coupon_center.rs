//! 0667 CouponCenter: every coupon on offer, filtered by kind on a strip, as cards that fold to the width; a card's key claims it and turns to claimed. (compose bb3b4726)

use ely_nsh_base::{CardVariant, HeadingVariant, StackVariant, card, heading, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CouponCenter`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CouponCenterProps {
    /// Each coupon's worth.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// What each needs.
    #[prop(default)]
    pub conditions: Prop<Vec<SharedString>>,
    /// Each coupon's kind: 1 store-wide, 2 category, 3 shipping.
    #[prop(default)]
    pub kinds: Prop<Vec<u32>>,
    /// Outlined or railed cards.
    #[prop(default)]
    pub variant: Prop<CouponCenterVariant>,
}

/// The looks of [`CouponCenter`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CouponCenterVariant {
    /// Outlined cards.
    #[default]
    Outline,
    /// Railed cards.
    Rail,
}

/// What a [`CouponCenter`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CouponCenterEvent {
    /// A coupon was claimed.
    #[args(index)]
    Claim(u32),
}

/// every coupon on offer, filtered by kind on a strip, as cards that fold to the width; a card's key claims it and turns to claimed.
#[component]
pub fn CouponCenter(props: CouponCenterProps, cx: Scope<CouponCenterEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let kind = signal(0u32);
            let claimed = signal(Vec::<u32>::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let cards = dynamic(move || {
                let k = kind.get();
                let kinds = props.kinds.get();
                stack().variant(StackVariant::Fold).children(props.values.get().into_iter().enumerate().filter(|(i, _)| k == 0 || kinds.get(*i).copied() == Some(k)).map(|(i, value)| {
                    let got = claimed.with(|c| c.contains(&(i as u32)));
                    card().title(value).body(props.conditions.with(|c| c.get(i).cloned().unwrap_or_default())).action(if got { copy::CQ_CLAIMED() } else { copy::CQ_CLAIM() })
                        .variant(match props.variant.get() { CouponCenterVariant::Outline => CardVariant::Outline, CouponCenterVariant::Rail => CardVariant::Rail })
                        .on_action(move || if !got { claimed.update(|c| c.push(i as u32)); cx.emit(CouponCenterEvent::Claim(i as u32)) })
                })).into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::CQ_TITLE()).variant(HeadingVariant::Title)
                )
                .child(
                    segmented_nav().label(copy::CQ_KINDS()).items(split(copy::CQ_KIND_NAMES())).current(Prop::bind(move || kind.get())).on_change(move |i: &u32| kind.set(*i))
                )
                .child(
                    cards
                )
        })
    })
}
