//! 2146 SpectatorControls: watching a match: the player followed, the camera mode, the replay's transport with its rail, and the playback speed. (compose d6285785)

use ely_nsh_base::{DropdownMenuVariant, MediaControlsVariant, Size, StackVariant, dropdown_menu, media_controls, playback_speed, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SpectatorControls`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SpectatorControlsProps {
    /// The players to follow.
    #[prop(default)]
    pub players: Prop<Vec<SharedString>>,
    /// The replay's playhead, in seconds.
    #[prop(default)]
    pub at: Prop<f64>,
    /// The replay's length, in seconds.
    #[prop(default)]
    pub length: Prop<f64>,
    /// The playback speed.
    #[prop(default)]
    pub speed: Prop<f64>,
    /// A bar or floating transport.
    #[prop(default)]
    pub variant: Prop<SpectatorControlsVariant>,
}

/// The looks of [`SpectatorControls`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SpectatorControlsVariant {
    /// A bar.
    #[default]
    Bar,
    /// Floating.
    Float,
}

/// What a [`SpectatorControls`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SpectatorControlsEvent {
    /// A player was followed.
    #[args(player)]
    Follow(u32),
    /// The camera mode changed.
    #[args(mode)]
    Camera(u32),
    /// The replay was moved.
    #[args(seconds)]
    Seek(f64),
}

/// watching a match: the player followed, the camera mode, the replay's transport with its rail, and the playback speed.
#[component]
pub fn SpectatorControls(props: SpectatorControlsProps, cx: Scope<SpectatorControlsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    dropdown_menu().label(copy::SE_FOLLOW()).trigger(copy::SE_FOLLOW()).items(props.players).checked(copy::SE_CHECKED()).variant(DropdownMenuVariant::Field)
                        .on_change(move |i: &u32| cx.emit(SpectatorControlsEvent::Follow(*i)))
                )
                .child(
                    segmented_control().label(copy::SE_CAMERA()).items(split(copy::SE_CAMERAS())).size(Size::Small).on_change(move |i: &u32| cx.emit(SpectatorControlsEvent::Camera(*i)))
                )
                .child(
                    media_controls().label(copy::SE_REPLAY()).at(props.at).duration(props.length).buffered(props.length).labels(split(copy::SE_KEYS()))
                        .variant(Prop::bind(move || match props.variant.get() { SpectatorControlsVariant::Bar => MediaControlsVariant::Bar, SpectatorControlsVariant::Float => MediaControlsVariant::Float }))
                        .on_seek(move |v: &f64| cx.emit(SpectatorControlsEvent::Seek(*v)))
                )
                .child(
                    playback_speed().label(copy::SE_SPEED()).value(props.speed).normal(copy::SE_NORMAL()).size(Size::Small)
                )
        })
    })
}
