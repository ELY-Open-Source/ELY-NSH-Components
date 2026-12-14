//! 2313 PmuWaveform: a phasor measurement unit: the waveform it samples on a scope, and its magnitude, angle, frequency and rate of change in a backlit window. (compose df1b3680)

use ely_nsh_base::{LcdReadoutVariant, OscilloscopeVariant, StackVariant, lcd_readout, oscilloscope, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PmuWaveform`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PmuWaveformProps {
    /// One period of the waveform, -1 to 1.
    #[prop(default)]
    pub samples: Prop<Vec<f32>>,
    /// Periods the trace moves by each second.
    #[prop(default)]
    pub rate: Prop<f32>,
    /// The readings, one window line each, up to 16 characters.
    #[prop(default)]
    pub readings: Prop<Vec<SharedString>>,
    /// Inverse or outline.
    #[prop(default)]
    pub variant: Prop<PmuWaveformVariant>,
}

/// The looks of [`PmuWaveform`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PmuWaveformVariant {
    /// Inverse.
    #[default]
    Inverse,
    /// Outline.
    Outline,
}

/// a phasor measurement unit: the waveform it samples on a scope, and its magnitude, angle, frequency and rate of change in a backlit window.
#[component]
pub fn PmuWaveform(props: PmuWaveformProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    oscilloscope().samples(props.samples).rate(props.rate).label(copy::PW_TITLE())
                        .variant(Prop::bind(move || match props.variant.get() { PmuWaveformVariant::Inverse => OscilloscopeVariant::Inverse, PmuWaveformVariant::Outline => OscilloscopeVariant::Outline }))
                )
                .child(
                    lcd_readout().label(copy::PW_READOUT()).lines(props.readings).labels(vec![SharedString::from(copy::PW_BACKLIGHT())]).variant(LcdReadoutVariant::Backlit)
                )
        })
    })
}
