//! 1292 MixerConsole: the whole mix on one desk: a fader per channel and the main fader, with the channels' peak meters above. (compose 39f40aa2)

use ely_nsh_base::{FaderBankEvent, FaderBankVariant, HeadingVariant, PeakMeterVariant, Size, StackVariant, fader_bank, heading, peak_meter, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MixerConsole`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MixerConsoleProps {
    /// The channel names.
    #[prop(default)]
    pub channels: Prop<Vec<SharedString>>,
    /// Each fader's level in dB, then the main level.
    #[prop(default)]
    pub levels: Prop<Vec<f32>>,
    /// Each channel's peak in dBFS, -60 to 0.
    #[prop(default)]
    pub peaks: Prop<Vec<f32>>,
    /// Strips or flush faders.
    #[prop(default)]
    pub variant: Prop<MixerConsoleVariant>,
}

/// The looks of [`MixerConsole`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MixerConsoleVariant {
    /// Separate strips.
    #[default]
    Strips,
    /// Flush faders.
    Flush,
}

/// What a [`MixerConsole`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MixerConsoleEvent {
    /// A fader moved; the main fader comes after the channels.
    #[args(fader, level)]
    Level(u32, f32),
    /// The peak holds were cleared.
    Reset,
}

/// the whole mix on one desk: a fader per channel and the main fader, with the channels' peak meters above.
#[component]
pub fn MixerConsole(props: MixerConsoleProps, cx: Scope<MixerConsoleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::MX_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    peak_meter().label(copy::MX_PEAKS()).channels(props.channels).values(props.peaks).labels(split(copy::MX_PEAK_WORDS())).variant(PeakMeterVariant::Zones).size(Size::Small).on_reset(move || cx.emit(MixerConsoleEvent::Reset))
                )
                .child(
                    fader_bank().label(copy::MX_FADERS()).channels(props.channels).values(props.levels).labels(split(copy::MX_FADER_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { MixerConsoleVariant::Strips => FaderBankVariant::Strips, MixerConsoleVariant::Flush => FaderBankVariant::Flush }))
                        .on_change(move |e: &FaderBankEvent| { let FaderBankEvent::Change(i, v) = e; cx.emit(MixerConsoleEvent::Level(*i, *v)) })
                )
        })
    })
}
