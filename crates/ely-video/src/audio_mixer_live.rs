//! 1487 AudioMixerLive: the live sound: a meter per input over a fader per input and the program fader. (compose dd463052)

use ely_nsh_base::{FaderBankEvent, FaderBankVariant, PeakMeterVariant, Size, StackVariant, fader_bank, peak_meter, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AudioMixerLive`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AudioMixerLiveProps {
    /// The inputs.
    #[prop(default)]
    pub inputs: Prop<Vec<SharedString>>,
    /// Each input's level now in dBFS.
    #[prop(default)]
    pub levels: Prop<Vec<f32>>,
    /// Each fader in dB, then the program fader.
    #[prop(default)]
    pub gains: Prop<Vec<f32>>,
    /// Strips or flush faders.
    #[prop(default)]
    pub variant: Prop<AudioMixerLiveVariant>,
}

/// The looks of [`AudioMixerLive`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AudioMixerLiveVariant {
    /// Strips.
    #[default]
    Strips,
    /// Flush faders.
    Flush,
}

/// What a [`AudioMixerLive`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AudioMixerLiveEvent {
    /// A fader moved; the program fader comes after the inputs.
    #[args(fader, db)]
    Change(u32, f32),
}

/// the live sound: a meter per input over a fader per input and the program fader.
#[component]
pub fn AudioMixerLive(props: AudioMixerLiveProps, cx: Scope<AudioMixerLiveEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    peak_meter().label(copy::AM_METERS()).channels(props.inputs).values(props.levels).labels(split(copy::AM_METER_WORDS())).variant(PeakMeterVariant::Zones).size(Size::Small)
                )
                .child(
                    fader_bank().label(copy::AM_FADERS()).channels(props.inputs).labels(split(copy::AM_WORDS())).values(props.gains).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { AudioMixerLiveVariant::Strips => FaderBankVariant::Strips, AudioMixerLiveVariant::Flush => FaderBankVariant::Flush }))
                        .on_change(move |e: &FaderBankEvent| { let FaderBankEvent::Change(i, v) = e; cx.emit(AudioMixerLiveEvent::Change(*i, *v)) })
                )
        })
    })
}
