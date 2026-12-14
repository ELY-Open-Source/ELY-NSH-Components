//! 0625 BarcodeScanSearch: find a product by its barcode: scanned with the camera or typed, the code drawn back as bars, then searched. (compose bb3b4726)

use ely_nsh_base::{BarcodeVariant, ButtonVariant, CameraCaptureVariant, StackVariant, TextVariant, barcode, button, camera_capture, stack, text, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BarcodeScanSearch`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BarcodeScanSearchProps {
    /// The camera feed.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The code the camera read.
    #[prop(default)]
    pub found: Prop<SharedString>,
    /// Ink or plate bars.
    #[prop(default)]
    pub variant: Prop<BarcodeScanSearchVariant>,
}

/// The looks of [`BarcodeScanSearch`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BarcodeScanSearchVariant {
    /// Ink bars.
    #[default]
    Ink,
    /// Bars on a plate.
    Plate,
}

/// What a [`BarcodeScanSearch`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BarcodeScanSearchEvent {
    /// The code was searched.
    #[args(code)]
    Search(String),
}

/// find a product by its barcode: scanned with the camera or typed, the code drawn back as bars, then searched.
#[component]
pub fn BarcodeScanSearch(props: BarcodeScanSearchProps, cx: Scope<BarcodeScanSearchEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let code = signal(SharedString::default());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let result = dynamic(move || if code.with(|c| c.is_empty()) { text().text(copy::BS_HINT()).variant(TextVariant::Muted).into_element() } else {
                stack().variant(StackVariant::Column)
                    .child(barcode().value(code.get()).label(copy::BS_CODE()).variant(match props.variant.get() { BarcodeScanSearchVariant::Ink => BarcodeVariant::Ink, BarcodeScanSearchVariant::Plate => BarcodeVariant::Plate }))
                    .child(button().label(copy::BS_SEARCH()).variant(ButtonVariant::Primary).on_press(move || cx.emit(BarcodeScanSearchEvent::Search(code.get().to_string()))))
                    .into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    camera_capture().label(copy::BS_CAMERA()).src(props.src).labels(split(copy::BS_CONTROLS())).variant(CameraCaptureVariant::Scan).on_capture(move || code.set(props.found.get()))
                )
                .child(
                    text_field().label(copy::BS_TYPE()).placeholder(copy::BS_PLACEHOLDER()).value(Prop::bind(move || code.get())).on_change(move |v: &String| code.set(v.clone().into()))
                )
                .child(
                    result
                )
        })
    })
}
