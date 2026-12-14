//! 1310 ChannelEq: a channel's four-band equalizer: the curve with a node per band and a bypass key, and the spectrum it shapes below. (compose 39f40aa2)

use ely_nsh_base::{EqCurveEvent, EqCurveVariant, Size, SpectrumAnalyzerVariant, StackVariant, eq_curve, spectrum_analyzer, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChannelEq`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChannelEqProps {
    /// The four band names, low shelf to high shelf.
    #[prop(default)]
    pub bands: Prop<Vec<SharedString>>,
    /// Per band, its frequency as a share of the log axis and its gain from -1 to 1.
    #[prop(default)]
    pub values: Prop<Vec<f32>>,
    /// The spectrum, 0 to 1, low to high.
    #[prop(default)]
    pub spectrum: Prop<Vec<f32>>,
    /// Inverse or outline screen.
    #[prop(default)]
    pub variant: Prop<ChannelEqVariant>,
}

/// The looks of [`ChannelEq`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChannelEqVariant {
    /// An inverse screen.
    #[default]
    Inverse,
    /// An outlined screen.
    Outline,
}

/// What a [`ChannelEq`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChannelEqEvent {
    /// A band moved.
    #[args(band, hz, db)]
    Change(u32, f32, f32),
    /// Bypass was switched.
    #[args(on)]
    Bypass(bool),
}

/// a channel's four-band equalizer: the curve with a node per band and a bypass key, and the spectrum it shapes below.
#[component]
pub fn ChannelEq(props: ChannelEqProps, cx: Scope<ChannelEqEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let screen = move || match props.variant.get() { ChannelEqVariant::Inverse => (EqCurveVariant::Inverse, SpectrumAnalyzerVariant::Inverse), ChannelEqVariant::Outline => (EqCurveVariant::Outline, SpectrumAnalyzerVariant::Outline) };
            stack().variant(StackVariant::Column)
                .child(
                    eq_curve().label(copy::CQ_CURVE()).bands(props.bands).values(props.values).labels(split(copy::CQ_WORDS())).size(Size::Small).variant(Prop::bind(move || screen().0))
                        .on_change(move |e: &EqCurveEvent| if let EqCurveEvent::Change(b, f, g) = e { cx.emit(ChannelEqEvent::Change(*b, *f, *g)) })
                        .on_bypass(move |v: &bool| cx.emit(ChannelEqEvent::Bypass(*v)))
                )
                .child(
                    spectrum_analyzer().label(copy::CQ_SPECTRUM()).values(props.spectrum).bands(split(copy::CQ_BANDS())).modes(split(copy::CQ_MODES())).labels(split(copy::CQ_SPECTRUM_WORDS())).size(Size::Small).variant(Prop::bind(move || screen().1))
                )
        })
    })
}
