//! 1947 SensitiveMediaBlur: a picture that may upset, laid under a hatched veil with why it is hidden and a view key; a switch shows such pictures always. (compose 514165b9)

use ely_nsh_base::{AspectRatioVariant, IconGlyph, IconVariant, ImageVariant, OverlayVariant, Size, StackVariant, SwitchVariant, aspect_ratio, icon, image, overlay, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SensitiveMediaBlur`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SensitiveMediaBlurProps {
    /// The picture.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Why it is hidden.
    #[prop(default)]
    pub reason: Prop<SharedString>,
    /// A hatched or dim veil.
    #[prop(default)]
    pub variant: Prop<SensitiveMediaBlurVariant>,
}

/// The looks of [`SensitiveMediaBlur`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SensitiveMediaBlurVariant {
    /// A hatched veil.
    #[default]
    Hatch,
    /// A dim veil.
    Dim,
}

/// What a [`SensitiveMediaBlur`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SensitiveMediaBlurEvent {
    /// The picture was shown.
    View,
    /// Such pictures are shown always or not.
    #[args(always)]
    Always(bool),
}

/// a picture that may upset, laid under a hatched veil with why it is hidden and a view key; a switch shows such pictures always.
#[component]
pub fn SensitiveMediaBlur(props: SensitiveMediaBlurProps, cx: Scope<SensitiveMediaBlurEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let veiled = signal(true);
            stack().variant(StackVariant::Column)
                .child(
                    overlay().open(veiled).message(copy::BL_TITLE()).detail(props.reason).dismiss(copy::BL_VIEW())
                        .variant(Prop::bind(move || match props.variant.get() { SensitiveMediaBlurVariant::Hatch => OverlayVariant::Hatch, SensitiveMediaBlurVariant::Dim => OverlayVariant::Dim }))
                        .on_dismiss(move || { veiled.set(false); cx.emit(SensitiveMediaBlurEvent::View) })
                        .child(
                            aspect_ratio().ratio(1.5).label(copy::BL_LABEL()).variant(AspectRatioVariant::Frame)
                                .child(
                                    image().src(props.src).alt(copy::BL_ALT()).fallback(copy::BL_MISSING()).ratio(1.5).variant(ImageVariant::Bleed)
                                )
                        )
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            icon().glyph(IconGlyph::EyeOff).variant(IconVariant::Muted).size(Size::Small)
                        )
                        .child(
                            switch().label(copy::BL_ALWAYS()).on(copy::BL_ON()).off(copy::BL_OFF()).variant(SwitchVariant::Dot).size(Size::Small)
                                .on_change(move |v: &bool| { if *v { veiled.set(false) } cx.emit(SensitiveMediaBlurEvent::Always(*v)) })
                        )
                )
        })
    })
}
