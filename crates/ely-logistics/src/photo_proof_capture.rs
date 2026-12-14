//! 0784 PhotoProofCapture: photos as proof of delivery: the camera, the shots taken so far in a strip that opens each, and a key to send them once there is one. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, CameraCaptureVariant, ImageGalleryVariant, StackVariant, button, camera_capture, image_gallery, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PhotoProofCapture`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PhotoProofCaptureProps {
    /// The camera feed.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The shots taken.
    #[prop(default)]
    pub photos: Prop<Vec<SharedString>>,
    /// A strip or grid of shots.
    #[prop(default)]
    pub variant: Prop<PhotoProofCaptureVariant>,
}

/// The looks of [`PhotoProofCapture`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PhotoProofCaptureVariant {
    /// A strip.
    #[default]
    Strip,
    /// A grid.
    Grid,
}

/// What a [`PhotoProofCapture`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PhotoProofCaptureEvent {
    /// A shot was taken.
    Capture,
    /// A shot was opened.
    #[args(photo)]
    Open(u32),
    /// The shots were sent.
    Send,
}

/// photos as proof of delivery: the camera, the shots taken so far in a strip that opens each, and a key to send them once there is one.
#[component]
pub fn PhotoProofCapture(props: PhotoProofCaptureProps, cx: Scope<PhotoProofCaptureEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    camera_capture().label(copy::PP_CAMERA()).src(props.src).labels(split(copy::PP_CONTROLS())).variant(CameraCaptureVariant::Photo).on_capture(move || cx.emit(PhotoProofCaptureEvent::Capture))
                )
                .child(
                    image_gallery().label(copy::PP_SHOTS()).images(props.photos).labels(split(copy::PP_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { PhotoProofCaptureVariant::Strip => ImageGalleryVariant::Strip, PhotoProofCaptureVariant::Grid => ImageGalleryVariant::Grid }))
                        .on_open(move |i: &u32| cx.emit(PhotoProofCaptureEvent::Open(*i)))
                )
                .child(
                    button().label(Prop::bind(move || SharedString::from(copy::PP_SEND().replace("{n}", &props.photos.with(|p| p.len()).to_string()))))
                        .variant(ButtonVariant::Primary).disabled(Prop::bind(move || props.photos.with(|p| p.is_empty()))).on_press(move || cx.emit(PhotoProofCaptureEvent::Send))
                )
        })
    })
}
