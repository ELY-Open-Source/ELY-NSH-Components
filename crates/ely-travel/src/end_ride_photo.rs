//! 1772 EndRidePhoto: ending the ride with proof: a frame for the parked scooter's photo, the parking checks to tick, and an end key that wakes once both are done. (compose cd2e5442)

use ely_nsh_base::{ButtonVariant, CheckboxGroupVariant, ImageUploaderVariant, StackVariant, button, checkbox_group, image_uploader, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EndRidePhoto`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EndRidePhotoProps {
    /// The photo taken; empty while none.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The checks ticked.
    #[prop(default)]
    pub checks: Prop<Vec<SharedString>>,
    /// A wide or square frame.
    #[prop(default)]
    pub variant: Prop<EndRidePhotoVariant>,
}

/// The looks of [`EndRidePhoto`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EndRidePhotoVariant {
    /// A wide frame.
    #[default]
    Wide,
    /// A square frame.
    Square,
}

/// What a [`EndRidePhoto`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EndRidePhotoEvent {
    /// Take photo was pressed.
    Photo,
    /// End ride was pressed.
    End,
}

/// ending the ride with proof: a frame for the parked scooter's photo, the parking checks to tick, and an end key that wakes once both are done.
#[component]
pub fn EndRidePhoto(props: EndRidePhotoProps, cx: Scope<EndRidePhotoEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let ticked = signal(props.checks.get_untracked().len());
            effect(move || ticked.set(props.checks.get().len()));
            stack().variant(StackVariant::Column)
                .child(
                    image_uploader().label(copy::EP_PHOTO()).src(props.src).labels(split(copy::EP_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { EndRidePhotoVariant::Wide => ImageUploaderVariant::Wide, EndRidePhotoVariant::Square => ImageUploaderVariant::Square }))
                        .on_choose(move || cx.emit(EndRidePhotoEvent::Photo))
                )
                .child(
                    checkbox_group().label(copy::EP_CHECKS()).items(split(copy::EP_ITEMS())).value(props.checks).variant(CheckboxGroupVariant::List)
                        .on_change(move |v: &Vec<String>| ticked.set(v.len()))
                )
                .child(
                    button().label(copy::EP_END()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || props.src.with(|s| s.is_empty()) || ticked.get() < ely_nsh_base::copy::parts(copy::EP_ITEMS()).into_iter().count()))
                        .on_press(move || cx.emit(EndRidePhotoEvent::End))
                )
        })
    })
}
