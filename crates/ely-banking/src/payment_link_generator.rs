//! 0545 PaymentLinkGenerator: a link to be paid by: amount, what it is for and whether it is used once or again; the link comes out as a code to copy, share or scan. (compose e926d1c2)

use ely_nsh_base::{ButtonVariant, CopyButtonVariant, NumberFieldVariant, NumberRange, QrCodeVariant, Size, StackVariant, button, copy_button, number_field, qr_code, segmented_control, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PaymentLinkGenerator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PaymentLinkGeneratorProps {
    /// The link's address before its query.
    #[prop(default)]
    pub base: Prop<SharedString>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Ink or accent code.
    #[prop(default)]
    pub variant: Prop<PaymentLinkGeneratorVariant>,
}

/// The looks of [`PaymentLinkGenerator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PaymentLinkGeneratorVariant {
    /// An ink code.
    #[default]
    Ink,
    /// An accent code.
    Accent,
}

/// What a [`PaymentLinkGenerator`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PaymentLinkGeneratorEvent {
    /// Sharing the link was asked for.
    #[args(link)]
    Share(String),
}

/// a link to be paid by: amount, what it is for and whether it is used once or again; the link comes out as a code to copy, share or scan.
#[component]
pub fn PaymentLinkGenerator(props: PaymentLinkGeneratorProps, cx: Scope<PaymentLinkGeneratorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let amount = signal(0.0f64);
            let memo = signal(String::new());
            let reuse = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let url = move || SharedString::from(format!("{}?amount={:.2}&currency={}&for={}&reuse={}", props.base.get(), amount.get(), props.currency.get(), memo.get().replace(' ', "+"), reuse.get()));
            stack().variant(StackVariant::Column)
                .child(
                    number_field().label(copy::LK_AMOUNT()).value(Prop::bind(move || amount.get())).range(NumberRange::new(0.0, 1e7, 0.01)).variant(NumberFieldVariant::Currency)
                        .on_change(move |v: &f64| amount.set(*v))
                )
                .child(
                    text_field().label(copy::LK_FOR()).placeholder(copy::LK_FOR_HINT()).value(Prop::bind(move || SharedString::from(memo.get())))
                        .on_change(move |v: &String| memo.set(v.clone()))
                )
                .child(
                    segmented_control().label(copy::LK_USE()).items(split(copy::LK_USES())).value(Prop::bind(move || reuse.get())).on_change(move |i: &u32| reuse.set(*i))
                )
                .child(
                    qr_code().value(Prop::bind(url)).label(copy::LK_CODE()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { PaymentLinkGeneratorVariant::Ink => QrCodeVariant::Ink, PaymentLinkGeneratorVariant::Accent => QrCodeVariant::Accent }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            copy_button().value(Prop::bind(url)).label(copy::LK_COPY()).variant(CopyButtonVariant::Outline)
                        )
                        .child(
                            button().label(copy::LK_SHARE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(PaymentLinkGeneratorEvent::Share(url().to_string())))
                        )
                )
        })
    })
}
