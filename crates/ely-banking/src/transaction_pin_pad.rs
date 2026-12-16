//! 0578 TransactionPinPad: a transaction PIN keyed on a pad that can scramble its digits, each digit filling a masked cell, sent once full. (compose e926d1c2)

use ely_nsh_base::{ButtonVariant, IconButtonVariant, IconGlyph, LinkVariant, OtpInputVariant, Size, StackVariant, button, icon_button, link, otp_input, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TransactionPinPad`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TransactionPinPadProps {
    /// The PIN's digits.
    #[prop(default)]
    pub length: Prop<u32>,
    /// Digits in order or scrambled.
    #[prop(default)]
    pub variant: Prop<TransactionPinPadVariant>,
    /// The keys' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`TransactionPinPad`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TransactionPinPadVariant {
    /// Digits in order.
    #[default]
    Ordered,
    /// Digits in a shuffled order.
    Scrambled,
}

/// What a [`TransactionPinPad`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TransactionPinPadEvent {
    /// The PIN was keyed.
    #[args(pin)]
    Complete(String),
    /// A reset was asked for.
    Forgot,
}

/// a transaction PIN keyed on a pad that can scramble its digits, each digit filling a masked cell, sent once full.
#[component]
pub fn TransactionPinPad(props: TransactionPinPadProps, cx: Scope<TransactionPinPadEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let typed = signal(String::new());
            let order = move || match props.variant.get() { TransactionPinPadVariant::Ordered => [1, 2, 3, 4, 5, 6, 7, 8, 9, 0], TransactionPinPadVariant::Scrambled => [7, 3, 9, 0, 5, 1, 8, 2, 6, 4] };
            let press = move |d: u32| typed.update(|t| if (t.len() as u32) < props.length.get() { t.push_str(&d.to_string()); if t.len() as u32 == props.length.get() { cx.emit(TransactionPinPadEvent::Complete(t.clone())) } });
            let pad = dynamic(move || stack().variant(StackVariant::Grid).columns(3)
                .children(order().into_iter().map(|d| button().label(d.to_string()).variant(ButtonVariant::Outline).size(props.size).on_press(move || press(d))))
                .child(icon_button().glyph(IconGlyph::Undo).label(copy::PN_DELETE()).variant(IconButtonVariant::Quiet).size(props.size).on_press(move || typed.update(|t| { t.pop(); })))
                .into_element());
            stack().variant(StackVariant::Center)
                .child(
                    otp_input().label(copy::PN_LABEL()).length(props.length).variant(OtpInputVariant::Pin).size(props.size).value(Prop::bind(move || SharedString::from(typed.get())))
                        .on_change(move |v: &String| typed.set(v.clone()))
                )
                .child(
                    pad
                )
                .child(
                    link().text(copy::PN_FORGOT()).variant(LinkVariant::Inline).on_press(move || cx.emit(TransactionPinPadEvent::Forgot))
                )
        })
    })
}
