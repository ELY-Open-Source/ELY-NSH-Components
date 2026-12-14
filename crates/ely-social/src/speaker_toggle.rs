//! 1924 SpeakerToggle: where the call is heard: earpiece, speaker or headset as segments, and the call volume beneath. (compose 514165b9)

use ely_nsh_base::{IconGlyph, IconVariant, SegmentedControlVariant, StackVariant, VolumeControlVariant, icon, segmented_control, stack, volume_control};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SpeakerToggle`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SpeakerToggleProps {
    /// 0 earpiece, 1 speaker, 2 headset.
    #[prop(default)]
    pub route: Prop<u32>,
    /// The call volume, 0 to 1.
    #[prop(default)]
    pub volume: Prop<f64>,
    /// Outline or solid segments.
    #[prop(default)]
    pub variant: Prop<SpeakerToggleVariant>,
}

/// The looks of [`SpeakerToggle`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SpeakerToggleVariant {
    /// Outline segments.
    #[default]
    Outline,
    /// Solid segments.
    Solid,
}

/// What a [`SpeakerToggle`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SpeakerToggleEvent {
    /// The route changed.
    #[args(route)]
    Route(u32),
    /// The volume changed.
    #[args(volume)]
    Volume(f64),
}

/// where the call is heard: earpiece, speaker or headset as segments, and the call volume beneath.
#[component]
pub fn SpeakerToggle(props: SpeakerToggleProps, cx: Scope<SpeakerToggleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    icon().glyph(IconGlyph::Volume).variant(IconVariant::Muted)
                )
                .child(
                    segmented_control().label(copy::SK_ROUTE()).items(split(copy::SK_ROUTES())).value(props.route)
                        .variant(Prop::bind(move || match props.variant.get() { SpeakerToggleVariant::Outline => SegmentedControlVariant::Outline, SpeakerToggleVariant::Solid => SegmentedControlVariant::Solid }))
                        .on_change(move |i: &u32| cx.emit(SpeakerToggleEvent::Route(*i)))
                )
                .child(
                    volume_control().label(copy::SK_VOLUME()).value(props.volume).mute(copy::SK_MUTE()).unmute(copy::SK_UNMUTE()).variant(VolumeControlVariant::Bar)
                        .on_change(move |v: &f64| cx.emit(SpeakerToggleEvent::Volume(*v)))
                )
        })
    })
}
