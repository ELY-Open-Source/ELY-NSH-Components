//! 1778 VehicleCheckPhotos: photos of the car before driving: the sides to shoot as steps, the photos taken so far, and a key to add the next. (compose f117ead0)

use ely_nsh_base::{ButtonVariant, ImageGalleryVariant, StackVariant, StepIndicatorVariant, button, image_gallery, stack, step_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VehicleCheckPhotos`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VehicleCheckPhotosProps {
    /// The photos taken, in side order.
    #[prop(default)]
    pub images: Prop<Vec<SharedString>>,
    /// A grid or a strip.
    #[prop(default)]
    pub variant: Prop<VehicleCheckPhotosVariant>,
}

/// The looks of [`VehicleCheckPhotos`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VehicleCheckPhotosVariant {
    /// A grid.
    #[default]
    Grid,
    /// A strip.
    Strip,
}

/// What a [`VehicleCheckPhotos`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VehicleCheckPhotosEvent {
    /// Add photo was pressed.
    Add,
}

/// photos of the car before driving: the sides to shoot as steps, the photos taken so far, and a key to add the next.
#[component]
pub fn VehicleCheckPhotos(props: VehicleCheckPhotosProps, cx: Scope<VehicleCheckPhotosEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    step_indicator().items(split(copy::VC_SIDES())).value(Prop::bind(move || props.images.with(|i| i.len() as u32))).step_label(copy::VC_STEP()).complete(copy::VC_TAKEN()).current(copy::VC_NOW()).upcoming(copy::VC_LATER()).variant(StepIndicatorVariant::Numbered)
                )
                .child(
                    image_gallery().label(copy::VC_PHOTOS()).images(props.images).captions(split(copy::VC_SIDES())).labels(split(copy::VC_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { VehicleCheckPhotosVariant::Grid => ImageGalleryVariant::Grid, VehicleCheckPhotosVariant::Strip => ImageGalleryVariant::Strip }))
                )
                .child(
                    button().label(copy::VC_ADD()).variant(ButtonVariant::Outline).on_press(move || cx.emit(VehicleCheckPhotosEvent::Add))
                )
        })
    })
}
