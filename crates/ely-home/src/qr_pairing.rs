//! 1598 QrPairing: pairing by the QR code on the device: the camera to scan it, or its setup code typed in. (compose 7fde77d6)

use ely_nsh_base::{CameraCaptureVariant, Size, StackVariant, camera_capture, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`QrPairing`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QrPairingProps {
    /// The camera feed; empty shows the plate.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The setup code typed.
    #[prop(default)]
    pub code: Prop<SharedString>,
    /// A photo or scan finder.
    #[prop(default)]
    pub variant: Prop<QrPairingVariant>,
}

/// The looks of [`QrPairing`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum QrPairingVariant {
    /// A photo finder.
    #[default]
    Photo,
    /// A scan finder.
    Scan,
}

/// What a [`QrPairing`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QrPairingEvent {
    /// The shutter was pressed.
    Scan,
    /// A setup code was submitted.
    #[args(code)]
    Code(String),
}

/// pairing by the QR code on the device: the camera to scan it, or its setup code typed in.
#[component]
pub fn QrPairing(props: QrPairingProps, cx: Scope<QrPairingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    camera_capture().label(copy::QP_LABEL()).src(props.src).labels(split(copy::QP_WORDS())).value(2)
                        .variant(Prop::bind(move || match props.variant.get() { QrPairingVariant::Photo => CameraCaptureVariant::Photo, QrPairingVariant::Scan => CameraCaptureVariant::Scan }))
                        .on_capture(move || cx.emit(QrPairingEvent::Scan))
                )
                .child(
                    text_field().label(copy::QP_CODE()).value(props.code).placeholder(copy::QP_PLACEHOLDER()).hint(copy::QP_HINT()).size(Size::Small)
                        .on_submit(move |t: &String| cx.emit(QrPairingEvent::Code(t.clone())))
                )
        })
    })
}
