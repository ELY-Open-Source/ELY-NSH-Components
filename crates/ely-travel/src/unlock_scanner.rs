//! 1769 UnlockScanner: unlocking by its code: a viewfinder that scans the QR code, the flash, and a field to type the code instead. (compose f117ead0)

use ely_nsh_base::{CameraCaptureVariant, DividerVariant, StackVariant, camera_capture, divider, masked_input, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`UnlockScanner`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct UnlockScannerProps {
    /// The camera feed.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The flash: 0 off, 1 on, 2 auto.
    #[prop(default)]
    pub flash: Prop<u32>,
    /// Scan window or photo frame.
    #[prop(default)]
    pub variant: Prop<UnlockScannerVariant>,
}

/// The looks of [`UnlockScanner`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum UnlockScannerVariant {
    /// A scan window.
    #[default]
    Scan,
    /// A photo frame.
    Photo,
}

/// What a [`UnlockScanner`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum UnlockScannerEvent {
    /// A typed code was complete.
    #[args(code)]
    Code(String),
    /// The flash changed.
    #[args(mode)]
    Flash(u32),
}

/// unlocking by its code: a viewfinder that scans the QR code, the flash, and a field to type the code instead.
#[component]
pub fn UnlockScanner(props: UnlockScannerProps, cx: Scope<UnlockScannerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    camera_capture().label(copy::US_VIEW()).src(props.src).labels(split(copy::US_WORDS())).value(props.flash)
                        .variant(Prop::bind(move || match props.variant.get() { UnlockScannerVariant::Scan => CameraCaptureVariant::Scan, UnlockScannerVariant::Photo => CameraCaptureVariant::Photo }))
                        .on_flash(move |m: &u32| cx.emit(UnlockScannerEvent::Flash(*m)))
                )
                .child(
                    divider().label(copy::US_OR()).variant(DividerVariant::Dotted)
                )
                .child(
                    masked_input().label(copy::US_CODE()).mask("### ###").hint(copy::US_CODE_HINT()).on_complete(move |c: &String| cx.emit(UnlockScannerEvent::Code(c.clone())))
                )
        })
    })
}
