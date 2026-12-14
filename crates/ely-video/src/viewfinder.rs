//! 1444 Viewfinder: the camera's viewfinder: the live picture with shutter, switch and flash keys, and the settings in a bar under it. (compose dd463052)

use ely_nsh_base::{CameraCaptureEvent, CameraCaptureVariant, StackVariant, StatusBarVariant, camera_capture, stack, status_bar};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`Viewfinder`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ViewfinderProps {
    /// The camera feed.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The ISO, shutter, aperture and white balance, as shown.
    #[prop(default)]
    pub settings: Prop<Vec<SharedString>>,
    /// The flash: 0 off, 1 on, 2 auto.
    #[prop(default)]
    pub flash: Prop<u32>,
    /// Photo or scan frame.
    #[prop(default)]
    pub variant: Prop<ViewfinderVariant>,
}

/// The looks of [`Viewfinder`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ViewfinderVariant {
    /// A photo frame.
    #[default]
    Photo,
    /// A scan frame.
    Scan,
}

/// What a [`Viewfinder`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ViewfinderEvent {
    /// The shutter was pressed.
    Capture,
    /// A tap asked to focus there.
    #[args(x, y)]
    Focus(f64, f64),
    /// A setting in the bar was pressed.
    #[args(setting)]
    Setting(u32),
}

/// the camera's viewfinder: the live picture with shutter, switch and flash keys, and the settings in a bar under it.
#[component]
pub fn Viewfinder(props: ViewfinderProps, cx: Scope<ViewfinderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    camera_capture().label(copy::VF_LABEL()).src(props.src).labels(split(copy::VF_WORDS())).value(props.flash)
                        .variant(Prop::bind(move || match props.variant.get() { ViewfinderVariant::Photo => CameraCaptureVariant::Photo, ViewfinderVariant::Scan => CameraCaptureVariant::Scan }))
                        .on_capture(move || cx.emit(ViewfinderEvent::Capture))
                        .on_focus(move |e: &CameraCaptureEvent| if let CameraCaptureEvent::Focus(x, y) = e { cx.emit(ViewfinderEvent::Focus(*x, *y)) })
                )
                .child(
                    status_bar().label(copy::VF_SETTINGS()).items(split(copy::VF_NAMES())).values(props.settings).variant(StatusBarVariant::Ink).on_select(move |i: &u32| cx.emit(ViewfinderEvent::Setting(*i)))
                )
        })
    })
}
