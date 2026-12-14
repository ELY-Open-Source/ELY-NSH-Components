//! 1658 AudioSettings: the sound: faders for bass, mid and treble with the overall level, and a pad that moves the sound between left and right, front and back. (compose eaaaed5c)

use ely_nsh_base::{FaderBankEvent, FaderBankVariant, StackVariant, XYPadEvent, fader_bank, stack, xy_pad};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AudioSettings`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AudioSettingsProps {
    /// Bass, mid, treble and overall, in dB.
    #[prop(default)]
    pub levels: Prop<Vec<f32>>,
    /// Left to right, then back to front, each 0 to 1.
    #[prop(default)]
    pub balance: Prop<Vec<f32>>,
    /// Strip or flush faders.
    #[prop(default)]
    pub variant: Prop<AudioSettingsVariant>,
}

/// The looks of [`AudioSettings`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AudioSettingsVariant {
    /// Strips.
    #[default]
    Strips,
    /// Flush.
    Flush,
}

/// What a [`AudioSettings`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AudioSettingsEvent {
    /// A fader moved.
    #[args(band, db)]
    Level(u32, f32),
    /// The balance moved.
    #[args(x, y)]
    Balance(f32, f32),
}

/// the sound: faders for bass, mid and treble with the overall level, and a pad that moves the sound between left and right, front and back.
#[component]
pub fn AudioSettings(props: AudioSettingsProps, cx: Scope<AudioSettingsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    fader_bank().label(copy::AU_TONE()).channels(split(copy::AU_BANDS())).labels(split(copy::AU_WORDS())).values(props.levels)
                        .variant(Prop::bind(move || match props.variant.get() { AudioSettingsVariant::Strips => FaderBankVariant::Strips, AudioSettingsVariant::Flush => FaderBankVariant::Flush }))
                        .on_change(move |e: &FaderBankEvent| { let FaderBankEvent::Change(i, v) = e; cx.emit(AudioSettingsEvent::Level(*i, *v)) })
                )
                .child(
                    xy_pad().label(copy::AU_BALANCE()).labels(split(copy::AU_AXES())).value(props.balance)
                        .on_change(move |e: &XYPadEvent| { let XYPadEvent::Change(x, y) = e; cx.emit(AudioSettingsEvent::Balance(*x, *y)) })
                )
        })
    })
}
