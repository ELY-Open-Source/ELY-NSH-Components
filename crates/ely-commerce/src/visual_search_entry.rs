//! 0620 VisualSearchEntry: search by a photo: a key opens a full-screen camera to frame the thing, or an upload for a picture already taken. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, CameraCaptureVariant, FullscreenModalVariant, Size, StackVariant, TextVariant, button, camera_capture, fullscreen_modal, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VisualSearchEntry`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VisualSearchEntryProps {
    /// The camera feed.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// A card or ink screen.
    #[prop(default)]
    pub variant: Prop<VisualSearchEntryVariant>,
    /// The key's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`VisualSearchEntry`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VisualSearchEntryVariant {
    /// A card screen.
    #[default]
    Card,
    /// An inverted screen.
    Ink,
}

/// What a [`VisualSearchEntry`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VisualSearchEntryEvent {
    /// A photo was taken to search by.
    Capture,
    /// A picture was chosen to search by.
    Upload,
}

/// search by a photo: a key opens a full-screen camera to frame the thing, or an upload for a picture already taken.
#[component]
pub fn VisualSearchEntry(props: VisualSearchEntryProps, cx: Scope<VisualSearchEntryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let open = signal(false);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    button().label(copy::VE_OPEN()).variant(ButtonVariant::Outline).size(props.size).on_press(move || open.set(true))
                )
                .child(
                    fullscreen_modal().open(Prop::bind(move || open.get())).title(copy::VE_TITLE()).close(copy::VE_CLOSE()).action(copy::VE_UPLOAD())
                        .variant(Prop::bind(move || match props.variant.get() { VisualSearchEntryVariant::Card => FullscreenModalVariant::Card, VisualSearchEntryVariant::Ink => FullscreenModalVariant::Ink }))
                        .on_action(move || cx.emit(VisualSearchEntryEvent::Upload)).on_close(move || open.set(false))
                        .child(
                            text().text(copy::VE_HOW()).variant(TextVariant::Muted)
                        )
                        .child(
                            camera_capture().label(copy::VE_CAMERA()).src(props.src).labels(split(copy::VE_CONTROLS())).variant(CameraCaptureVariant::Scan)
                                .on_capture(move || cx.emit(VisualSearchEntryEvent::Capture))
                        )
                )
        })
    })
}
