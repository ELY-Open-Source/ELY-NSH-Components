//! 1274 TrackHeader: the head of a track: a lamp lit while it plays, its mute, solo and record keys, and a volume knob. (compose 39f40aa2)

use ely_nsh_base::{LedIndicatorVariant, Size, StackVariant, ToggleButtonVariant, knob, led_indicator, stack, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TrackHeader`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TrackHeaderProps {
    /// The track name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The volume, 0 to 1.
    #[prop(default)]
    pub volume: Prop<f32>,
    /// The keys down: 0 mute, 1 solo, 2 record.
    #[prop(default)]
    pub held: Prop<Vec<u32>>,
    /// The track plays now.
    #[prop(default)]
    pub playing: Prop<bool>,
    /// Ink or accent keys.
    #[prop(default)]
    pub variant: Prop<TrackHeaderVariant>,
}

/// The looks of [`TrackHeader`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TrackHeaderVariant {
    /// Ink keys.
    #[default]
    Ink,
    /// Accent keys.
    Accent,
}

/// What a [`TrackHeader`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TrackHeaderEvent {
    /// A key was pressed: 0 mute, 1 solo, 2 record.
    #[args(key, on)]
    Key(u32, bool),
    /// The volume moved.
    #[args(value)]
    Volume(f32),
}

/// the head of a track: a lamp lit while it plays, its mute, solo and record keys, and a volume knob.
#[component]
pub fn TrackHeader(props: TrackHeaderProps, cx: Scope<TrackHeaderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let keys = dynamic(move || stack().variant(StackVariant::Row).children(ely_nsh_base::copy::parts(copy::TH_KEYS()).into_iter().enumerate().map(move |(i, k)| { let i = i as u32;
                toggle_button().label(k).pressed(props.held.with(|h| h.contains(&i))).size(Size::Small)
                    .variant(if i == 2 { ToggleButtonVariant::Accent } else { match props.variant.get() { TrackHeaderVariant::Ink => ToggleButtonVariant::Ink, TrackHeaderVariant::Accent => ToggleButtonVariant::Accent } })
                    .on_change(move |v: &bool| cx.emit(TrackHeaderEvent::Key(i, *v))) })).into_element());
            stack().variant(StackVariant::Row)
                .child(
                    led_indicator().label(props.name).lit(props.playing).on(copy::TH_PLAYING()).off(copy::TH_IDLE()).variant(LedIndicatorVariant::Signal).size(Size::Small)
                )
                .child(
                    keys
                )
                .child(
                    knob().label(copy::TH_VOLUME()).value(props.volume).min(0.0).max(1.0).step(0.01).size(Size::Small).on_change(move |v: &f32| cx.emit(TrackHeaderEvent::Volume(*v)))
                )
        })
    })
}
