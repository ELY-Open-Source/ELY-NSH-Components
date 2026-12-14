//! 1355 DeesserPanel: a de-esser: the spectrum where the hiss sits, the frequency it listens at, how much it cuts, and a key to hear only what it cuts. (compose 39f40aa2)

use ely_nsh_base::{NumberRange, Size, SliderVariant, SpectrumAnalyzerVariant, StackVariant, ToggleButtonVariant, knob, slider, spectrum_analyzer, stack, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DeesserPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DeesserPanelProps {
    /// The spectrum, 0 to 1, low to high.
    #[prop(default)]
    pub spectrum: Prop<Vec<f32>>,
    /// The listen frequency in Hz, 2000 to 12000.
    #[prop(default)]
    pub frequency: Prop<f64>,
    /// The cut, 0 to 1.
    #[prop(default)]
    pub amount: Prop<f32>,
    /// Listening to the cut only.
    #[prop(default)]
    pub pressed: Prop<bool>,
    /// Inverse or outline screen.
    #[prop(default)]
    pub variant: Prop<DeesserPanelVariant>,
}

/// The looks of [`DeesserPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DeesserPanelVariant {
    /// An inverse screen.
    #[default]
    Inverse,
    /// An outlined screen.
    Outline,
}

/// What a [`DeesserPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DeesserPanelEvent {
    /// The frequency moved.
    #[args(hz)]
    Frequency(f64),
    /// The amount moved.
    #[args(amount)]
    Amount(f32),
    /// Listen was switched.
    #[args(on)]
    Listen(bool),
}

/// a de-esser: the spectrum where the hiss sits, the frequency it listens at, how much it cuts, and a key to hear only what it cuts.
#[component]
pub fn DeesserPanel(props: DeesserPanelProps, cx: Scope<DeesserPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    spectrum_analyzer().label(copy::DE_SPECTRUM()).values(props.spectrum).bands(split(copy::DE_BANDS())).modes(split(copy::DE_MODES())).labels(split(copy::DE_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { DeesserPanelVariant::Inverse => SpectrumAnalyzerVariant::Inverse, DeesserPanelVariant::Outline => SpectrumAnalyzerVariant::Outline }))
                )
                .child(
                    slider().label(copy::DE_FREQUENCY()).format(copy::DE_HZ()).value(Prop::bind(move || vec![props.frequency.get()])).range(NumberRange::new(2000.0, 12000.0, 50.0)).variant(SliderVariant::Bar).size(Size::Small)
                        .on_change(move |v: &Vec<f64>| cx.emit(DeesserPanelEvent::Frequency(v.first().copied().unwrap_or(6000.0))))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            knob().label(copy::DE_AMOUNT()).value(props.amount).min(0.0).max(1.0).step(0.01).size(Size::Small).on_change(move |v: &f32| cx.emit(DeesserPanelEvent::Amount(*v)))
                        )
                        .child(
                            toggle_button().label(copy::DE_LISTEN()).pressed(props.pressed).variant(ToggleButtonVariant::Accent).size(Size::Small).on_change(move |v: &bool| cx.emit(DeesserPanelEvent::Listen(*v)))
                        )
                )
        })
    })
}
