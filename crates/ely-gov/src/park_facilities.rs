//! 2513 ParkFacilities: what a park offers: the parks as tabs, the chosen park's photo, and its facilities with their opening hours. (compose 13cd6e1b)

use ely_nsh_base::{ImageVariant, SegmentedNavVariant, Size, StackVariant, image, list, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ParkFacilities`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ParkFacilitiesProps {
    /// The parks.
    #[prop(default)]
    pub parks: Prop<Vec<SharedString>>,
    /// Each park's photo.
    #[prop(default)]
    pub photos: Prop<Vec<SharedString>>,
    /// Each park's facilities.
    #[prop(default)]
    pub facilities: Prop<Vec<Vec<SharedString>>>,
    /// Each facility's hours, per park.
    #[prop(default)]
    pub hours: Prop<Vec<Vec<SharedString>>>,
    /// A framed or full-bleed photo.
    #[prop(default)]
    pub variant: Prop<ParkFacilitiesVariant>,
}

/// The looks of [`ParkFacilities`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ParkFacilitiesVariant {
    /// A framed photo.
    #[default]
    Frame,
    /// A full-bleed photo.
    Bleed,
}

/// What a [`ParkFacilities`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ParkFacilitiesEvent {
    /// A park was chosen.
    #[args(park)]
    Park(u32),
}

/// what a park offers: the parks as tabs, the chosen park's photo, and its facilities with their opening hours.
#[component]
pub fn ParkFacilities(props: ParkFacilitiesProps, cx: Scope<ParkFacilitiesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            let of = |v: &Vec<Vec<SharedString>>, i: u32| v.get(i as usize).cloned().unwrap_or_default();
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::PF_PARKS()).items(props.parks).current(Prop::bind(move || at.get())).variant(SegmentedNavVariant::Open)
                        .on_change(move |i: &u32| { at.set(*i); cx.emit(ParkFacilitiesEvent::Park(*i)) })
                )
                .child(
                    image().src(Prop::bind(move || props.photos.with(|p| p.get(at.get() as usize).cloned().unwrap_or_default()))).alt(Prop::bind(move || props.parks.with(|p| p.get(at.get() as usize).cloned().unwrap_or_default()))).fallback(copy::PF_NO_PHOTO()).ratio(2.0)
                        .variant(Prop::bind(move || match props.variant.get() { ParkFacilitiesVariant::Frame => ImageVariant::Frame, ParkFacilitiesVariant::Bleed => ImageVariant::Bleed }))
                )
                .child(
                    list().label(copy::PF_FACILITIES()).items(Prop::bind(move || props.facilities.with(|f| of(f, at.get())))).descriptions(Prop::bind(move || props.hours.with(|h| of(h, at.get())))).empty(copy::PF_NONE()).size(Size::Small)
                )
        })
    })
}
