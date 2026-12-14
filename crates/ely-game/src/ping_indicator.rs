//! 2137 PingIndicator: the connection: bars for its quality, the round trip in milliseconds, and the packets being lost. (compose d6285785)

use ely_nsh_base::{CaptionVariant, SignalBarsVariant, Size, StackVariant, caption, mono_readout, signal_bars, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PingIndicator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PingIndicatorProps {
    /// The round trip, in milliseconds.
    #[prop(default)]
    pub ms: Prop<u32>,
    /// Packets lost, in percent.
    #[prop(default)]
    pub loss: Prop<f64>,
    /// Signal or ink bars.
    #[prop(default)]
    pub variant: Prop<PingIndicatorVariant>,
}

/// The looks of [`PingIndicator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PingIndicatorVariant {
    /// Signal bars.
    #[default]
    Signal,
    /// Ink bars.
    Ink,
}

/// the connection: bars for its quality, the round trip in milliseconds, and the packets being lost.
#[component]
pub fn PingIndicator(props: PingIndicatorProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let bars = move || match props.ms.get() { 0..=40 => 4, 41..=80 => 3, 81..=150 => 2, _ => 1 };
            stack().variant(StackVariant::Row)
                .child(
                    signal_bars().label(copy::PI_LABEL()).value(Prop::bind(bars)).total(4u32).labels(split(copy::PI_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { PingIndicatorVariant::Signal => SignalBarsVariant::Signal, PingIndicatorVariant::Ink => SignalBarsVariant::Ink }))
                )
                .child(
                    mono_readout().label(copy::PI_PING()).value(Prop::bind(move || SharedString::from(props.ms.get().to_string()))).unit(copy::PI_MS()).places(3u32).size(Size::Small)
                )
                .child(
                    caption().text(Prop::bind(move || SharedString::from(copy::PI_LOSS().replace("{n}", &format!("{:.1}", props.loss.get()))))).variant(CaptionVariant::Note)
                )
        })
    })
}
