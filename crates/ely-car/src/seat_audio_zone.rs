//! 1659 SeatAudioZone: which seats hear the music, a latching key for each seat, and the level for the zone. (compose eaaaed5c)

use ely_nsh_base::{Size, StackVariant, VolumeControlVariant, stack, toggle_button, volume_control};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SeatAudioZone`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SeatAudioZoneProps {
    /// The seats in the zone: 0 driver, 1 front passenger, 2 rear left, 3 rear right.
    #[prop(default)]
    pub seats: Prop<Vec<u32>>,
    /// The zone's level, 0 to 1.
    #[prop(default)]
    pub volume: Prop<f64>,
    /// A bar or meter level.
    #[prop(default)]
    pub variant: Prop<SeatAudioZoneVariant>,
}

/// The looks of [`SeatAudioZone`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SeatAudioZoneVariant {
    /// A bar.
    #[default]
    Bar,
    /// A meter.
    Meter,
}

/// What a [`SeatAudioZone`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SeatAudioZoneEvent {
    /// A seat was switched.
    #[args(seat, on)]
    Seat(u32, bool),
    /// The level moved.
    #[args(level)]
    Volume(f64),
}

/// which seats hear the music, a latching key for each seat, and the level for the zone.
#[component]
pub fn SeatAudioZone(props: SeatAudioZoneProps, cx: Scope<SeatAudioZoneEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let names = ely_nsh_base::copy::parts(copy::SZ_SEATS()).into_iter().collect::<Vec<_>>();
            let seat = move |i: u32| toggle_button().label(names[i as usize].clone()).pressed(Prop::bind(move || props.seats.with(|s| s.contains(&i)))).size(Size::Small).on_change(move |v: &bool| cx.emit(SeatAudioZoneEvent::Seat(i, *v)));
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Grid).columns(2)
                        .child(
                            seat(0)
                        )
                        .child(
                            seat(1)
                        )
                        .child(
                            seat(2)
                        )
                        .child(
                            seat(3)
                        )
                )
                .child(
                    volume_control().label(copy::SZ_LEVEL()).value(props.volume).mute(copy::SZ_MUTE()).unmute(copy::SZ_UNMUTE())
                        .variant(Prop::bind(move || match props.variant.get() { SeatAudioZoneVariant::Bar => VolumeControlVariant::Bar, SeatAudioZoneVariant::Meter => VolumeControlVariant::Meter }))
                        .on_change(move |v: &f64| cx.emit(SeatAudioZoneEvent::Volume(*v)))
                )
        })
    })
}
