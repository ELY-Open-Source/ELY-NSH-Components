//! 2480 ViolationReview: reviewing a traffic violation: the evidence photos, the plate, offence, place and time, a reason when rejecting, and approve or reject keys. (compose 13cd6e1b)

use ely_nsh_base::{DescriptionListVariant, ImageGalleryVariant, PanelVariant, Size, button_group, description_list, image_gallery, panel, radio_group};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ViolationReview`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ViolationReviewProps {
    /// The evidence photos.
    #[prop(default)]
    pub photos: Prop<Vec<SharedString>>,
    /// Plate, offence, place and time.
    #[prop(default)]
    pub facts: Prop<Vec<SharedString>>,
    /// The case number.
    #[prop(default)]
    pub case: Prop<SharedString>,
    /// A grid or a strip of photos.
    #[prop(default)]
    pub variant: Prop<ViolationReviewVariant>,
}

/// The looks of [`ViolationReview`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ViolationReviewVariant {
    /// A grid.
    #[default]
    Grid,
    /// A strip.
    Strip,
}

/// What a [`ViolationReview`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ViolationReviewEvent {
    /// The case was decided.
    #[args(approved, reason)]
    Decide(bool, u32),
}

/// reviewing a traffic violation: the evidence photos, the plate, offence, place and time, a reason when rejecting, and approve or reject keys.
#[component]
pub fn ViolationReview(props: ViolationReviewProps, cx: Scope<ViolationReviewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let reason = signal(0u32);
            panel().title(props.case).meta(copy::VV_META()).variant(PanelVariant::Ruled)
                .child(
                    image_gallery().label(copy::VV_PHOTOS()).images(props.photos).labels(split(copy::VV_GALLERY()))
                        .variant(Prop::bind(move || match props.variant.get() { ViolationReviewVariant::Grid => ImageGalleryVariant::Grid, ViolationReviewVariant::Strip => ImageGalleryVariant::Strip }))
                )
                .child(
                    description_list().title(copy::VV_FACTS()).terms(split(copy::VV_TERMS())).details(props.facts).variant(DescriptionListVariant::Rows)
                )
                .child(
                    radio_group().label(copy::VV_REASON()).items(split(copy::VV_REASONS())).value(Prop::bind(move || reason.get())).size(Size::Small).on_change(move |i: &u32| reason.set(*i))
                )
                .child(
                    button_group().label(copy::VV_DECIDE()).items(split(copy::VV_KEYS())).on_press(move |i: &u32| cx.emit(ViolationReviewEvent::Decide(*i == 0, reason.get())))
                )
        })
    })
}
