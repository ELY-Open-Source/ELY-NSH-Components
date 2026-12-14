//! 1346 TapeMachineView: a tape machine: the reels turning with play, stop, rewind and fast forward and the tape speed, the counter, and the VU meters. (compose 39f40aa2)

use ely_nsh_base::{Size, StackVariant, TapeCounterVariant, TapeReelEvent, TapeReelVariant, VuMeterVariant, stack, tape_counter, tape_reel, vu_meter};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TapeMachineView`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TapeMachineViewProps {
    /// The tape position in seconds.
    #[prop(default)]
    pub position: Prop<f32>,
    /// The tape length in seconds.
    #[prop(default)]
    pub length: Prop<f32>,
    /// The tape speeds, slow first.
    #[prop(default)]
    pub speeds: Prop<Vec<SharedString>>,
    /// The left and right levels in VU, -20 to 3.
    #[prop(default)]
    pub levels: Prop<Vec<f32>>,
    /// Paper or ink reels.
    #[prop(default)]
    pub variant: Prop<TapeMachineViewVariant>,
}

/// The looks of [`TapeMachineView`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TapeMachineViewVariant {
    /// Paper reels.
    #[default]
    Paper,
    /// Ink reels.
    Ink,
}

/// What a [`TapeMachineView`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TapeMachineViewEvent {
    /// The transport changed: 0 stop, 1 play, 2 rewind, 3 fast forward.
    #[args(action, seconds)]
    Transport(u32, f32),
    /// Another speed was chosen.
    #[args(speed)]
    Speed(u32),
    /// The counter was zeroed.
    Zero,
}

/// a tape machine: the reels turning with play, stop, rewind and fast forward and the tape speed, the counter, and the VU meters.
#[component]
pub fn TapeMachineView(props: TapeMachineViewProps, cx: Scope<TapeMachineViewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(props.position.get_untracked());
            effect(move || at.set(props.position.get()));
            stack().variant(StackVariant::Column)
                .child(
                    tape_reel().label(copy::TM_REELS()).value(Prop::bind(move || at.get())).duration(props.length).speeds(props.speeds).labels(split(copy::TM_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { TapeMachineViewVariant::Paper => TapeReelVariant::Paper, TapeMachineViewVariant::Ink => TapeReelVariant::Ink }))
                        .on_transport(move |e: &TapeReelEvent| if let TapeReelEvent::Transport(k, s) = e { at.set(*s); cx.emit(TapeMachineViewEvent::Transport(*k, *s)) })
                        .on_speed(move |i: &u32| cx.emit(TapeMachineViewEvent::Speed(*i)))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            tape_counter().label(copy::TM_COUNTER()).value(Prop::bind(move || at.get() as i32)).labels(split(copy::TM_COUNTER_WORDS())).variant(TapeCounterVariant::Drum).size(Size::Small).on_reset(move || cx.emit(TapeMachineViewEvent::Zero))
                        )
                        .child(
                            vu_meter().label(copy::TM_METERS()).channels(split(copy::TM_SIDES())).values(props.levels).readout(copy::TM_READOUT()).variant(VuMeterVariant::Window).size(Size::Small)
                        )
                )
        })
    })
}
