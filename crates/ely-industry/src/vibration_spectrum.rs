//! 2211 VibrationSpectrum: a machine's vibration spectrum: the overall level against its alarm limit, a lamp past it, and the amplitude by frequency band to freeze. (compose 247baaca)

use ely_nsh_base::{HeadingVariant, LedIndicatorVariant, Size, SpectrumAnalyzerVariant, StackVariant, heading, led_indicator, mono_readout, spectrum_analyzer, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VibrationSpectrum`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VibrationSpectrumProps {
    /// The machine point.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Amplitude per band, 0 to 1.
    #[prop(default)]
    pub values: Prop<Vec<f32>>,
    /// Each band's frequency.
    #[prop(default)]
    pub bands: Prop<Vec<SharedString>>,
    /// Overall velocity.
    #[prop(default)]
    pub overall: Prop<f32>,
    /// The alarm limit.
    #[prop(default)]
    pub limit: Prop<f32>,
    /// Inverse or outline.
    #[prop(default)]
    pub variant: Prop<VibrationSpectrumVariant>,
}

/// The looks of [`VibrationSpectrum`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VibrationSpectrumVariant {
    /// Inverse.
    #[default]
    Inverse,
    /// Outline.
    Outline,
}

/// What a [`VibrationSpectrum`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VibrationSpectrumEvent {
    /// The trace was frozen or let run.
    #[args(frozen)]
    Freeze(bool),
}

/// a machine's vibration spectrum: the overall level against its alarm limit, a lamp past it, and the amplitude by frequency band to freeze.
#[component]
pub fn VibrationSpectrum(props: VibrationSpectrumProps, cx: Scope<VibrationSpectrumEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.name).variant(HeadingVariant::Section)
                        )
                        .child(
                            mono_readout().label(copy::VS_OVERALL()).value(Prop::bind(move || SharedString::from(format!("{:.1}", props.overall.get())))).unit(copy::VS_UNIT()).places(5u32).size(Size::Small)
                        )
                        .child(
                            led_indicator().label(copy::VS_ALARM()).lit(Prop::bind(move || props.overall.get() >= props.limit.get())).on(copy::VS_OVER()).off(copy::VS_UNDER()).variant(LedIndicatorVariant::Accent).size(Size::Small)
                        )
                )
                .child(
                    spectrum_analyzer().label(copy::VS_TITLE()).values(props.values).bands(props.bands).modes(split(copy::VS_MODES())).labels(split(copy::VS_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { VibrationSpectrumVariant::Inverse => SpectrumAnalyzerVariant::Inverse, VibrationSpectrumVariant::Outline => SpectrumAnalyzerVariant::Outline }))
                        .on_freeze(move |v: &bool| cx.emit(VibrationSpectrumEvent::Freeze(*v)))
                )
        })
    })
}
