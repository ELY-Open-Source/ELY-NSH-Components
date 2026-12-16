//! 0506 QrScanPay: paying by scanning: the viewfinder framed for a code; once read, the merchant shows with an amount to pay. (compose e926d1c2)

use ely_nsh_base::{CameraCaptureVariant, CardVariant, NumberFieldVariant, NumberRange, StackVariant, TextVariant, camera_capture, card, number_field, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`QrScanPay`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QrScanPayProps {
    /// The merchant the scanned code names.
    #[prop(default)]
    pub merchant: Prop<SharedString>,
    /// The camera feed; empty shows the plate.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Scan frame or photo frame.
    #[prop(default)]
    pub variant: Prop<QrScanPayVariant>,
}

/// The looks of [`QrScanPay`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum QrScanPayVariant {
    /// A scan frame.
    #[default]
    Scan,
    /// A photo frame.
    Photo,
}

/// What a [`QrScanPay`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QrScanPayEvent {
    /// A code was read.
    Scan,
    /// Paying was confirmed.
    #[args(amount)]
    Pay(f64),
}

/// paying by scanning: the viewfinder framed for a code; once read, the merchant shows with an amount to pay.
#[component]
pub fn QrScanPay(props: QrScanPayProps, cx: Scope<QrScanPayEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let read = signal(false);
            let amount = signal(0.0f64);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let found = dynamic(move || if !read.get() { text().text(copy::QS_AIM()).variant(TextVariant::Muted).into_element() } else {
                card().title(props.merchant.get()).body(copy::QS_FOUND()).action(copy::QS_PAY()).variant(CardVariant::Rail)
                    .on_action(move || if amount.get() > 0.0 { cx.emit(QrScanPayEvent::Pay(amount.get())) })
                    .child(number_field().label(copy::QS_AMOUNT()).value(amount.get()).range(NumberRange::new(0.0, 1e7, 0.01)).variant(NumberFieldVariant::Currency).on_change(move |v: &f64| amount.set(*v)))
                    .into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    found
                )
                .child(
                    camera_capture().label(copy::QS_VIEWFINDER()).src(props.src).labels(split(copy::QS_CAMERA()))
                        .variant(Prop::bind(move || match props.variant.get() { QrScanPayVariant::Scan => CameraCaptureVariant::Scan, QrScanPayVariant::Photo => CameraCaptureVariant::Photo }))
                        .on_capture(move || { read.set(true); cx.emit(QrScanPayEvent::Scan) })
                )
        })
    })
}
