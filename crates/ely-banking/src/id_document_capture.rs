//! 0571 IdDocumentCapture: photographing an ID: the kind picked, the front then the back framed for scanning, both shown side by side once taken. (compose e926d1c2)

use ely_nsh_base::{CameraCaptureVariant, ImageVariant, StackVariant, TextVariant, camera_capture, image, segmented_control, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`IdDocumentCapture`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct IdDocumentCaptureProps {
    /// The camera feed; empty shows the plate.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The front photo, once taken.
    #[prop(default)]
    pub front: Prop<SharedString>,
    /// The back photo, once taken.
    #[prop(default)]
    pub back: Prop<SharedString>,
    /// Scan or photo frame.
    #[prop(default)]
    pub variant: Prop<IdDocumentCaptureVariant>,
}

/// The looks of [`IdDocumentCapture`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IdDocumentCaptureVariant {
    /// A scan frame.
    #[default]
    Scan,
    /// A photo frame.
    Photo,
}

/// What a [`IdDocumentCapture`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IdDocumentCaptureEvent {
    /// A side was photographed: 0 front, 1 back.
    #[args(kind, side)]
    Capture(u32, u32),
}

/// photographing an ID: the kind picked, the front then the back framed for scanning, both shown side by side once taken.
#[component]
pub fn IdDocumentCapture(props: IdDocumentCaptureProps, cx: Scope<IdDocumentCaptureEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let kind = signal(0u32);
            let side = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::ID_KIND()).items(split(copy::ID_KINDS())).value(Prop::bind(move || kind.get())).on_change(move |i: &u32| kind.set(*i))
                )
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(ely_nsh_base::copy::parts(copy::ID_SIDES()).into_iter().nth(side.get().min(1) as usize).unwrap_or_default())))
                )
                .child(
                    camera_capture().label(copy::ID_VIEWFINDER()).src(props.src).labels(split(copy::ID_CAMERA()))
                        .variant(Prop::bind(move || match props.variant.get() { IdDocumentCaptureVariant::Scan => CameraCaptureVariant::Scan, IdDocumentCaptureVariant::Photo => CameraCaptureVariant::Photo }))
                        .on_capture(move || { cx.emit(IdDocumentCaptureEvent::Capture(kind.get(), side.get().min(1))); side.set(side.get() + 1) })
                )
                .child(
                    stack().variant(StackVariant::Grid).columns(2)
                        .child(
                            image().src(props.front).alt(copy::ID_FRONT()).caption(copy::ID_FRONT()).fallback(copy::ID_NONE()).ratio(1.586).variant(ImageVariant::Frame)
                        )
                        .child(
                            image().src(props.back).alt(copy::ID_BACK()).caption(copy::ID_BACK()).fallback(copy::ID_NONE()).ratio(1.586).variant(ImageVariant::Frame)
                        )
                )
        })
    })
}
