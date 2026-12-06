//! CameraCapture: a viewfinder with corner marks, the shutter between switch and an empty slot, then Retake and Use photo once a photo is in.

use nsh_base::theme;
use nsh_core::{
    element::{ImageSrc, ResizeMode, is_desktop},
    prelude::*,
};

use super::{
    button::{ButtonVariant, button},
    glyph::Glyph,
    icon_button::{IconButtonVariant, icon_button},
    tokens::{LINE, RADIUS, SPACE, SPACE_SMALL, Size},
    typography::body,
};
use crate::copy;

/// The props of [`CameraCapture`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CameraCaptureProps {
    /// The photo taken; the app owns it, from the camera or NSH's picker.
    #[prop(default)]
    pub photo: Prop<Option<ImageSrc>>,
    /// What screen readers call the viewfinder; Viewfinder when empty.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Small, default or large shutter.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No taking; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`CameraCapture`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CameraCaptureEvent {
    /// The shutter was pressed.
    Capture,
    /// Switch camera was pressed.
    Switch,
    /// Retake was pressed.
    Retake,
    /// Use photo was pressed.
    Use,
}

/// One corner mark: two 1pt strokes 16pt long.
fn corner(top: bool, left: bool) -> View {
    let mark = view()
        .absolute()
        .w(px(16.0))
        .h(px(16.0))
        .border_color(move || theme().foreground);
    let mark = if top {
        mark.top(px(12.0)).border_t(LINE)
    } else {
        mark.bottom(px(12.0)).border_b(LINE)
    };
    if left {
        mark.left(px(12.0)).border_l(LINE)
    } else {
        mark.right(px(12.0)).border_r(LINE)
    }
}

/// NSH 0.4.0 has no camera feed (A71): the frame shows the app's photo, or says there is no feed.
#[component]
pub fn CameraCapture(props: CameraCaptureProps, cx: Scope<CameraCaptureEvent>) -> impl IntoElement {
    // A photo shows unless NSH reports it failed to load; Use waits until it has loaded.
    let failed = signal(false);
    let loaded = signal(false);
    let held = move || props.photo.with(Option::is_some);
    let taken = move || held() && !failed.get();
    let name = move || {
        let given = props.label.get();
        let name = if given.is_empty() {
            SharedString::from(copy::CAMERA_LABEL)
        } else {
            given
        };
        if taken() {
            name
        } else {
            format!("{name}, {}", copy::CAMERA_UNAVAILABLE).into()
        }
    };
    let finder = view()
        .relative()
        .w_full()
        .overflow_hidden()
        .rounded(RADIUS)
        .bg(move || theme().muted)
        .aspect_ratio(if is_desktop() { 4.0 / 3.0 } else { 3.0 / 4.0 })
        .role(AccessibilityRole::Image)
        .label(name)
        .items_center()
        .justify_center()
        .child(dynamic(move || {
            failed.set(false);
            loaded.set(false);
            props.photo.get().map(|src| {
                nsh_core::prelude::image(src)
                    .absolute()
                    .inset_0()
                    .object_fit(ResizeMode::Cover)
                    .accessibility_elements_hidden(true)
                    .on_load(move |_: &nsh_core::Size<nsh_core::element::DevicePixels>| loaded.set(true))
                    .on_error(move |message: &str| {
                        log::error!(target: "ely_nsh::camera_capture", "the photo did not load: {message}");
                        failed.set(true);
                    })
            })
        }))
        .child(when(move || !taken(), || body(copy::CAMERA_UNAVAILABLE)))
        .child(corner(true, true))
        .child(corner(true, false))
        .child(corner(false, true))
        .child(corner(false, false));
    let size = props.size.get_untracked();
    let shooting = move || {
        view()
            .flex_row()
            .items_center()
            .justify_between()
            .w_full()
            .child(
                icon_button()
                    .glyph(Glyph::SwitchCamera)
                    .size(Size::Small)
                    .disabled(props.disabled)
                    .on_press(move || cx.emit(CameraCaptureEvent::Switch)),
            )
            .child(
                icon_button()
                    .glyph(Glyph::Record)
                    .label(copy::CAMERA_CAPTURE)
                    .variant(IconButtonVariant::Outline)
                    .size(match size {
                        Size::Small => Size::Default,
                        _ => Size::Large,
                    })
                    .disabled(props.disabled)
                    .on_press(move || cx.emit(CameraCaptureEvent::Capture)),
            )
            .child(view().w(px(44.0)))
    };
    let reviewing = move || {
        view()
            .flex_row()
            .items_center()
            .justify_end()
            .gap(SPACE_SMALL)
            .w_full()
            .child(
                button()
                    .label(copy::CAMERA_RETAKE)
                    .size(size)
                    .disabled(props.disabled)
                    .on_press(move || cx.emit(CameraCaptureEvent::Retake)),
            )
            .child(
                button()
                    .label(copy::CAMERA_USE)
                    .variant(ButtonVariant::Primary)
                    .size(size)
                    .disabled(move || props.disabled.get() || !loaded.get() || failed.get())
                    .on_press(move || cx.emit(CameraCaptureEvent::Use)),
            )
    };
    view()
        .flex_col()
        .gap(SPACE)
        .w_full()
        .child(finder)
        .child(dynamic(move || {
            if held() {
                reviewing().into_element()
            } else {
                shooting().into_element()
            }
        }))
        .into_element()
}
