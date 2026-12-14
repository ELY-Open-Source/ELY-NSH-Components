//! 1926 CameraFlip: the key that turns the camera round: the preview at its ratio, which camera is in use, and the turn key. (compose 514165b9)

use ely_nsh_base::{AspectRatioVariant, CaptionVariant, IconButtonVariant, IconGlyph, ImageVariant, StackVariant, aspect_ratio, caption, icon_button, image, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CameraFlip`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CameraFlipProps {
    /// The camera's picture.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// 0 the front camera, 1 the back camera.
    #[prop(default)]
    pub facing: Prop<u32>,
    /// A framed or plain preview.
    #[prop(default)]
    pub variant: Prop<CameraFlipVariant>,
}

/// The looks of [`CameraFlip`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CameraFlipVariant {
    /// A framed preview.
    #[default]
    Frame,
    /// A plain preview.
    Plain,
}

/// What a [`CameraFlip`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CameraFlipEvent {
    /// The camera turned: 0 front, 1 back.
    #[args(facing)]
    Flip(u32),
}

/// the key that turns the camera round: the preview at its ratio, which camera is in use, and the turn key.
#[component]
pub fn CameraFlip(props: CameraFlipProps, cx: Scope<CameraFlipEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let facing = signal(props.facing.get_untracked());
            effect(move || facing.set(props.facing.get()));
            stack().variant(StackVariant::Column)
                .child(
                    aspect_ratio().ratio(0.75).label(copy::CF_PREVIEW())
                        .variant(Prop::bind(move || match props.variant.get() { CameraFlipVariant::Frame => AspectRatioVariant::Frame, CameraFlipVariant::Plain => AspectRatioVariant::Plain }))
                        .child(
                            image().src(props.src).alt(copy::CF_PREVIEW()).fallback(copy::CF_NONE()).ratio(0.75).variant(ImageVariant::Bleed)
                        )
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            caption().variant(CaptionVariant::Figure).text(Prop::bind(move || SharedString::from(ely_nsh_base::copy::parts(copy::CF_SIDES()).into_iter().nth(facing.get().min(1) as usize).unwrap_or_default())))
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Turn).label(copy::CF_FLIP()).variant(IconButtonVariant::Floating)
                                .on_press(move || { facing.update(|f| *f = 1 - (*f).min(1)); cx.emit(CameraFlipEvent::Flip(facing.get_untracked())) })
                        )
                )
        })
    })
}
