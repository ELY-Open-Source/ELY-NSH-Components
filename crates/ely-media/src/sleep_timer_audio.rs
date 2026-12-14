//! 2001 SleepTimerAudio: stopping playback later: a choice of minutes or the end of the episode, then a ring of the time left and a cancel key. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, ProgressRingVariant, RadioGroupVariant, Size, StackVariant, button, progress_ring, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SleepTimerAudio`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SleepTimerAudioProps {
    /// The choice: 0 off, then each option.
    #[prop(default)]
    pub choice: Prop<u32>,
    /// The share of the time still to run, 0 to 1.
    #[prop(default)]
    pub left: Prop<f64>,
    /// The minutes still to run.
    #[prop(default)]
    pub minutes: Prop<u32>,
    /// Ticks or segments.
    #[prop(default)]
    pub variant: Prop<SleepTimerAudioVariant>,
}

/// The looks of [`SleepTimerAudio`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SleepTimerAudioVariant {
    /// Ticks.
    #[default]
    Ticks,
    /// Segments.
    Segments,
}

/// What a [`SleepTimerAudio`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SleepTimerAudioEvent {
    /// The timer was set: 0 off.
    #[args(choice)]
    Set(u32),
}

/// stopping playback later: a choice of minutes or the end of the episode, then a ring of the time left and a cancel key.
#[component]
pub fn SleepTimerAudio(props: SleepTimerAudioProps, cx: Scope<SleepTimerAudioEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let pick = signal(props.choice.get_untracked());
            effect(move || pick.set(props.choice.get()));
            let ring = dynamic(move || if pick.get() == 0 { stack().variant(StackVariant::Row).into_element() } else {
              stack().variant(StackVariant::Row)
                .child(progress_ring().label(SharedString::from(copy::ST_LEFT().replace("{n}", &props.minutes.get().to_string()))).format(copy::ST_FORMAT()).value(props.left.get().clamp(0.0, 1.0) * 100.0)
                  .variant(match props.variant.get() { SleepTimerAudioVariant::Ticks => ProgressRingVariant::Ticks, SleepTimerAudioVariant::Segments => ProgressRingVariant::Segments }).size(Size::Small))
                .child(button().label(copy::ST_CANCEL()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || { pick.set(0); cx.emit(SleepTimerAudioEvent::Set(0)) })).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    radio_group().label(copy::ST_LABEL()).items(split(copy::ST_OPTIONS())).value(Prop::bind(move || pick.get())).variant(RadioGroupVariant::List).size(Size::Small)
                        .on_change(move |i: &u32| { pick.set(*i); cx.emit(SleepTimerAudioEvent::Set(*i)) })
                )
                .child(
                    ring
                )
        })
    })
}
