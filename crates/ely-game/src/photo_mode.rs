//! 2108 PhotoMode: photo mode: the frame as it will be taken, field of view, exposure and focus on sliders, a filter, a grid to frame by, and the capture key. (compose d6285785)

use ely_nsh_base::{IconButtonVariant, IconGlyph, NumberRange, Size, StackVariant, VideoFrameVariant, icon_button, segmented_control, slider, stack, video_frame};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PhotoMode`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PhotoModeProps {
    /// The current frame.
    #[prop(default)]
    pub frame: Prop<SharedString>,
    /// Field of view, in degrees.
    #[prop(default)]
    pub fov: Prop<f64>,
    /// Exposure, -2 to 2.
    #[prop(default)]
    pub exposure: Prop<f64>,
    /// Focus distance, in metres.
    #[prop(default)]
    pub focus: Prop<f64>,
    /// The filter.
    #[prop(default)]
    pub filter: Prop<u32>,
    /// Monitor or bare frame.
    #[prop(default)]
    pub variant: Prop<PhotoModeVariant>,
}

/// The looks of [`PhotoMode`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PhotoModeVariant {
    /// A monitor frame.
    #[default]
    Monitor,
    /// A bare frame.
    Bare,
}

/// What a [`PhotoMode`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PhotoModeEvent {
    /// The capture key was pressed.
    Capture,
    /// The filter changed.
    #[args(filter)]
    Filter(u32),
}

/// photo mode: the frame as it will be taken, field of view, exposure and focus on sliders, a filter, a grid to frame by, and the capture key.
#[component]
pub fn PhotoMode(props: PhotoModeProps, cx: Scope<PhotoModeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    video_frame().src(props.frame).title(copy::PH_TITLE()).timecode(Prop::bind(move || SharedString::from(copy::PH_FOV().replace("{n}", &format!("{:.0}", props.fov.get())))))
                        .variant(Prop::bind(move || match props.variant.get() { PhotoModeVariant::Monitor => VideoFrameVariant::Monitor, PhotoModeVariant::Bare => VideoFrameVariant::Bare }))
                )
                .child(
                    slider().label(copy::PH_FOV_LABEL()).range(NumberRange::new(20.0, 110.0, 1.0)).format(copy::PH_DEGREES()).value(Prop::bind(move || vec![props.fov.get()]))
                )
                .child(
                    slider().label(copy::PH_EXPOSURE()).range(NumberRange::new(-2.0, 2.0, 0.1)).format(copy::PH_EV()).value(Prop::bind(move || vec![props.exposure.get()]))
                )
                .child(
                    slider().label(copy::PH_FOCUS()).range(NumberRange::new(0.5, 50.0, 1.0)).format(copy::PH_METRES()).value(Prop::bind(move || vec![props.focus.get()]))
                )
                .child(
                    segmented_control().label(copy::PH_FILTER()).items(split(copy::PH_FILTERS())).value(props.filter).on_change(move |i: &u32| cx.emit(PhotoModeEvent::Filter(*i)))
                )
                .child(
                    icon_button().glyph(IconGlyph::Camera).label(copy::PH_CAPTURE()).variant(IconButtonVariant::Primary).size(Size::Large).on_press(move || cx.emit(PhotoModeEvent::Capture))
                )
        })
    })
}
