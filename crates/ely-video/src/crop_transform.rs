//! 1424 CropTransform: the crop and scale of a clip: a frame to drag over the picture with aspect choices, and the scale to drag. (compose dd463052)

use ely_nsh_base::{ImageCropperVariant, NumberRange, Size, StackVariant, image_cropper, scrubbable_number, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CropTransform`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CropTransformProps {
    /// The picture.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The frame as shares: left, top, width, height.
    #[prop(default)]
    pub crop: Prop<Vec<f64>>,
    /// The scale in percent.
    #[prop(default)]
    pub scale: Prop<f64>,
    /// Thirds or plain frame.
    #[prop(default)]
    pub variant: Prop<CropTransformVariant>,
}

/// The looks of [`CropTransform`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CropTransformVariant {
    /// A frame with thirds.
    #[default]
    Thirds,
    /// A plain frame.
    Plain,
}

/// What a [`CropTransform`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CropTransformEvent {
    /// The frame moved.
    #[args(frame)]
    Crop(Vec<f64>),
    /// The picture turned, quarter turns.
    #[args(turns)]
    Rotate(u32),
    /// The scale moved.
    #[args(percent)]
    Scale(f64),
}

/// the crop and scale of a clip: a frame to drag over the picture with aspect choices, and the scale to drag.
#[component]
pub fn CropTransform(props: CropTransformProps, cx: Scope<CropTransformEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    image_cropper().src(props.src).label(copy::CT_ASPECT()).aspects(split(copy::CT_ASPECTS())).labels(split(copy::CT_WORDS())).value(props.crop)
                        .variant(Prop::bind(move || match props.variant.get() { CropTransformVariant::Thirds => ImageCropperVariant::Thirds, CropTransformVariant::Plain => ImageCropperVariant::Plain }))
                        .on_change(move |v: &Vec<f64>| cx.emit(CropTransformEvent::Crop(v.clone())))
                        .on_rotate(move |t: &u32| cx.emit(CropTransformEvent::Rotate(*t)))
                )
                .child(
                    scrubbable_number().label(copy::CT_SCALE()).format(copy::CT_PERCENT()).value(props.scale).range(NumberRange::new(10.0, 400.0, 1.0)).size(Size::Small).on_change(move |v: &f64| cx.emit(CropTransformEvent::Scale(*v)))
                )
        })
    })
}
