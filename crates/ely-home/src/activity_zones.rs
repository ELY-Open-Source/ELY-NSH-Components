//! 1552 ActivityZones: the zone a camera watches for motion, framed on its picture, and how keen it is. (compose 7fde77d6)

use ely_nsh_base::{ImageCropperVariant, SegmentedControlVariant, Size, StackVariant, image_cropper, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ActivityZones`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ActivityZonesProps {
    /// The camera's picture.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The zone as shares of the picture: left, top, width, height.
    #[prop(default)]
    pub zone: Prop<Vec<f64>>,
    /// Thirds or plain guides.
    #[prop(default)]
    pub variant: Prop<ActivityZonesVariant>,
}

/// The looks of [`ActivityZones`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ActivityZonesVariant {
    /// Thirds guides.
    #[default]
    Thirds,
    /// No guides.
    Plain,
}

/// What a [`ActivityZones`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ActivityZonesEvent {
    /// The zone moved.
    #[args(zone)]
    Change(Vec<f64>),
    /// The sensitivity changed: 0 low, 1 medium, 2 high.
    #[args(level)]
    Sensitivity(u32),
}

/// the zone a camera watches for motion, framed on its picture, and how keen it is.
#[component]
pub fn ActivityZones(props: ActivityZonesProps, cx: Scope<ActivityZonesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    image_cropper().src(props.src).label(copy::AZ_SHAPE()).aspects(split(copy::AZ_ASPECTS())).labels(split(copy::AZ_WORDS())).value(props.zone)
                        .variant(Prop::bind(move || match props.variant.get() { ActivityZonesVariant::Thirds => ImageCropperVariant::Thirds, ActivityZonesVariant::Plain => ImageCropperVariant::Plain }))
                        .on_change(move |v: &Vec<f64>| cx.emit(ActivityZonesEvent::Change(v.clone())))
                )
                .child(
                    segmented_control().label(copy::AZ_SENSITIVITY()).items(split(copy::AZ_LEVELS())).value(1).size(Size::Small).variant(SegmentedControlVariant::Solid).on_change(move |i: &u32| cx.emit(ActivityZonesEvent::Sensitivity(*i)))
                )
        })
    })
}
