//! MediaControls: play, the seek rail with its time, the volume on desktops and full screen, in one row.

use nsh_core::{element::is_desktop, prelude::*};

use super::{
    glyph::Glyph,
    icon_button::{IconButtonVariant, icon_button},
    scrubber::{ScrubberVariant, scrubber},
    tokens::{SPACE_SMALL, Size},
};

/// The props of [`MediaControls`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MediaControlsProps {
    /// What screen readers call the bar: the title playing.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Whether it plays; the app owns it and hears `onPlaying`.
    #[prop(default)]
    pub playing: Prop<bool>,
    /// Where it stands, in seconds.
    #[prop(default)]
    pub position: Prop<f64>,
    /// Its length in seconds; 0 while unknown.
    #[prop(default)]
    pub length: Prop<f64>,
    /// The level, from 0 to 1.
    #[prop(default = 1.0)]
    pub volume: Prop<f64>,
    /// Whether the player fills the screen; the app owns it and hears `onExpand`.
    #[prop(default)]
    pub expanded: Prop<bool>,
    /// Small, default or large keys and rails.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of [`MediaControls`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MediaControlsEvent {
    /// Play or pause was pressed: whether it should now play.
    Playing(bool),
    /// The rail settled on a new position, in seconds.
    Seek(f64),
    /// The volume settled on a new level.
    Volume(f64),
    /// Full screen was pressed: whether it should now fill the screen.
    Expand(bool),
}

/// The app owns every state; each key and rail only reports. Phones leave the volume to the hardware keys.
#[component]
pub fn MediaControls(props: MediaControlsProps, cx: Scope<MediaControlsEvent>) -> impl IntoElement {
    let size = props.size.get_untracked();
    let volume = is_desktop().then(|| {
        view().w(px(160.0)).child(
            scrubber()
                .variant(ScrubberVariant::Volume)
                .value(props.volume)
                .max(1.0)
                .size(Size::Small)
                .on_change(move |v: &f64| cx.emit(MediaControlsEvent::Volume(*v))),
        )
    });
    view()
        .flex_row()
        .items_center()
        .gap(SPACE_SMALL)
        .w_full()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .child(
            icon_button()
                .glyph(move || {
                    if props.playing.get() {
                        Glyph::Pause
                    } else {
                        Glyph::Play
                    }
                })
                .variant(IconButtonVariant::Outline)
                .size(size)
                .on_press(move || {
                    cx.emit(MediaControlsEvent::Playing(!props.playing.get_untracked()))
                }),
        )
        .child(
            view().flex_1().min_w(px(0.0)).child(
                scrubber()
                    .value(props.position)
                    .max(props.length)
                    .size(size)
                    .on_change(move |to: &f64| cx.emit(MediaControlsEvent::Seek(*to))),
            ),
        )
        .children(volume)
        .child(
            icon_button()
                .glyph(move || {
                    if props.expanded.get() {
                        Glyph::Collapse
                    } else {
                        Glyph::Expand
                    }
                })
                .size(Size::Small)
                .on_press(move || {
                    cx.emit(MediaControlsEvent::Expand(!props.expanded.get_untracked()))
                }),
        )
        .into_element()
}
