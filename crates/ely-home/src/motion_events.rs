//! 1541 MotionEvents: the snapshots motion took today, each with its time, and keys to show only people, vehicles or animals. (compose 7fde77d6)

use ely_nsh_base::{ImageGalleryVariant, SegmentedControlVariant, Size, StackVariant, image_gallery, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MotionEvents`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MotionEventsProps {
    /// The snapshots.
    #[prop(default)]
    pub images: Prop<Vec<SharedString>>,
    /// When each was taken, with what it saw.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// A grid or strip.
    #[prop(default)]
    pub variant: Prop<MotionEventsVariant>,
}

/// The looks of [`MotionEvents`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MotionEventsVariant {
    /// A grid.
    #[default]
    Grid,
    /// A strip.
    Strip,
}

/// What a [`MotionEvents`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MotionEventsEvent {
    /// A snapshot was opened.
    #[args(index)]
    Open(u32),
    /// The kind shown changed: 0 all, 1 people, 2 vehicles, 3 animals.
    #[args(kind)]
    Filter(u32),
}

/// the snapshots motion took today, each with its time, and keys to show only people, vehicles or animals.
#[component]
pub fn MotionEvents(props: MotionEventsProps, cx: Scope<MotionEventsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::ME_FILTER()).items(split(copy::ME_KINDS())).value(0).size(Size::Small).variant(SegmentedControlVariant::Outline).on_change(move |i: &u32| cx.emit(MotionEventsEvent::Filter(*i)))
                )
                .child(
                    image_gallery().label(copy::ME_LABEL()).images(props.images).captions(props.times).labels(split(copy::ME_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { MotionEventsVariant::Grid => ImageGalleryVariant::Grid, MotionEventsVariant::Strip => ImageGalleryVariant::Strip }))
                        .on_open(move |i: &u32| cx.emit(MotionEventsEvent::Open(*i)))
                )
        })
    })
}
