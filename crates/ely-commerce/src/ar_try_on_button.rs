//! 0606 ArTryOnButton: a key that opens the camera in a sheet to try the product on, with how to frame yourself; without a camera feed it says the device cannot. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, CalloutVariant, CameraCaptureVariant, DrawerVariant, Size, StackVariant, TextVariant, button, callout, camera_capture, drawer, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ArTryOnButton`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ArTryOnButtonProps {
    /// The product to try on.
    #[prop(default)]
    pub product: Prop<SharedString>,
    /// The camera feed; empty when the device has none.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Outlined or accent key.
    #[prop(default)]
    pub variant: Prop<ArTryOnButtonVariant>,
    /// The key's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`ArTryOnButton`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ArTryOnButtonVariant {
    /// An outlined key.
    #[default]
    Outline,
    /// An accent key.
    Accent,
}

/// What a [`ArTryOnButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ArTryOnButtonEvent {
    /// A try-on shot was taken.
    Capture,
}

/// a key that opens the camera in a sheet to try the product on, with how to frame yourself; without a camera feed it says the device cannot.
#[component]
pub fn ArTryOnButton(props: ArTryOnButtonProps, cx: Scope<ArTryOnButtonEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let open = signal(false);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let inside = dynamic(move || if props.src.with(|s| s.is_empty()) {
                callout().title(copy::AR_NONE()).body(copy::AR_NONE_BODY()).variant(CalloutVariant::Warning).into_element()
            } else {
                stack().variant(StackVariant::Column)
                    .child(text().text(copy::AR_HOW()).variant(TextVariant::Muted))
                    .child(camera_capture().label(SharedString::from(copy::AR_CAMERA().replace("{product}", &props.product.get()))).src(props.src.get()).labels(split(copy::AR_CONTROLS())).variant(CameraCaptureVariant::Photo)
                        .on_capture(move || cx.emit(ArTryOnButtonEvent::Capture)))
                    .into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    button().label(copy::AR_OPEN()).size(props.size).on_press(move || open.set(true))
                        .variant(Prop::bind(move || match props.variant.get() { ArTryOnButtonVariant::Outline => ButtonVariant::Outline, ArTryOnButtonVariant::Accent => ButtonVariant::Accent }))
                )
                .child(
                    drawer().open(Prop::bind(move || open.get())).title(copy::AR_TITLE()).close(copy::AR_CLOSE()).grabber(copy::AR_GRABBER()).variant(DrawerVariant::Bottom).on_close(move || open.set(false))
                        .child(inside)
                )
        })
    })
}
