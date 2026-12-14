//! 1363 MultibandCompressor: a compressor split into bands: the two crossover points, a threshold fader per band, and the gain each band takes off. (compose 39f40aa2)

use ely_nsh_base::{FaderBankEvent, FaderBankVariant, LedBarVariant, NumberRange, Size, SliderVariant, StackVariant, fader_bank, led_bar, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MultibandCompressor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MultibandCompressorProps {
    /// The two crossover points in Hz.
    #[prop(default)]
    pub crossovers: Prop<Vec<f64>>,
    /// Each band's threshold, 0 to 1 of -60 to 0 dB.
    #[prop(default)]
    pub thresholds: Prop<Vec<f32>>,
    /// Each band's gain taken off, 0 to 1.
    #[prop(default)]
    pub reductions: Prop<Vec<f32>>,
    /// Block or dot lamps.
    #[prop(default)]
    pub variant: Prop<MultibandCompressorVariant>,
}

/// The looks of [`MultibandCompressor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MultibandCompressorVariant {
    /// Block lamps.
    #[default]
    Block,
    /// Dot lamps.
    Dot,
}

/// What a [`MultibandCompressor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MultibandCompressorEvent {
    /// A crossover moved.
    #[args(hz)]
    Crossover(Vec<f64>),
    /// A band's threshold moved.
    #[args(band, value)]
    Threshold(u32, f32),
}

/// a compressor split into bands: the two crossover points, a threshold fader per band, and the gain each band takes off.
#[component]
pub fn MultibandCompressor(props: MultibandCompressorProps, cx: Scope<MultibandCompressorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let lamps = dynamic(move || stack().variant(StackVariant::Row).children(ely_nsh_base::copy::parts(copy::MC_BANDS()).into_iter().enumerate().map(move |(i, n)|
                led_bar().label(n).value(props.reductions.with(|r| r.get(i).copied().unwrap_or(0.0))).readout(copy::MC_READOUT()).segments(10).size(Size::Small)
                    .variant(match props.variant.get() { MultibandCompressorVariant::Block => LedBarVariant::Block, MultibandCompressorVariant::Dot => LedBarVariant::Dot }))).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    slider().label(copy::MC_SPLIT()).format(copy::MC_HZ()).thumbs(split(copy::MC_THUMBS())).value(props.crossovers).range(NumberRange::new(40.0, 16000.0, 10.0)).variant(SliderVariant::Range).size(Size::Small)
                        .on_change(move |v: &Vec<f64>| cx.emit(MultibandCompressorEvent::Crossover(v.clone())))
                )
                .child(
                    fader_bank().label(copy::MC_THRESHOLDS()).channels(split(copy::MC_BANDS())).labels(split(copy::MC_WORDS())).values(props.thresholds).variant(FaderBankVariant::Strips).size(Size::Small)
                        .on_change(move |e: &FaderBankEvent| { let FaderBankEvent::Change(b, v) = e; cx.emit(MultibandCompressorEvent::Threshold(*b, *v)) })
                )
                .child(
                    lamps
                )
        })
    })
}
