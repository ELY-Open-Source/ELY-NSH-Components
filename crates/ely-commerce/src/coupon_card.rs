//! 0666 CouponCard: a coupon cut like a ticket: the value large, what it needs and when it runs out across a perforated rule, claimed with a key that then latches. (compose bb3b4726)

use ely_nsh_base::{DividerVariant, FrameVariant, HeadingVariant, StackVariant, TextVariant, ToggleButtonVariant, divider, frame, heading, stack, text, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CouponCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CouponCardProps {
    /// What the coupon is worth.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// What it needs to apply.
    #[prop(default)]
    pub condition: Prop<SharedString>,
    /// When it runs out.
    #[prop(default)]
    pub expires: Prop<SharedString>,
    /// A dotted or ruled perforation.
    #[prop(default)]
    pub variant: Prop<CouponCardVariant>,
}

/// The looks of [`CouponCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CouponCardVariant {
    /// A dotted perforation.
    #[default]
    Dotted,
    /// A ruled perforation.
    Rule,
}

/// What a [`CouponCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CouponCardEvent {
    /// The coupon was claimed.
    Claim,
}

/// a coupon cut like a ticket: the value large, what it needs and when it runs out across a perforated rule, claimed with a key that then latches.
#[component]
pub fn CouponCard(props: CouponCardProps, cx: Scope<CouponCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let claimed = signal(false);
            frame().tag(copy::CU_TAG()).variant(FrameVariant::Bracket)
                .child(
                    heading().text(props.value).variant(HeadingVariant::Display)
                )
                .child(
                    text().text(props.condition).variant(TextVariant::Body)
                )
                .child(
                    divider().label(copy::CU_CUT())
                        .variant(Prop::bind(move || match props.variant.get() { CouponCardVariant::Dotted => DividerVariant::Dotted, CouponCardVariant::Rule => DividerVariant::Rule }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::CU_EXPIRES().replace("{when}", &props.expires.get()))))
                        )
                        .child(
                            toggle_button().pressed(Prop::bind(move || claimed.get())).variant(ToggleButtonVariant::Accent).disabled(Prop::bind(move || claimed.get()))
                                .label(Prop::bind(move || SharedString::from(if claimed.get() { copy::CU_CLAIMED() } else { copy::CU_CLAIM() })))
                                .on_change(move |_: &bool| { claimed.set(true); cx.emit(CouponCardEvent::Claim) })
                        )
                )
        })
    })
}
