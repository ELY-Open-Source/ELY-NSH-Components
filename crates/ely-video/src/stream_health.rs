//! 1483 StreamHealth: how the stream is holding up: the link bars with a health lamp, and the bitrate, frame rate, dropped frames and round trip. (compose dd463052)

use ely_nsh_base::{KpiStripVariant, LedIndicatorVariant, SignalBarsVariant, Size, StackVariant, kpi_strip, led_indicator, signal_bars, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StreamHealth`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StreamHealthProps {
    /// The link bars lit, 0 to 5.
    #[prop(default)]
    pub bars: Prop<u32>,
    /// The bitrate, frame rate, dropped frames and round trip, as shown.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// Signal or ink bars.
    #[prop(default)]
    pub variant: Prop<StreamHealthVariant>,
}

/// The looks of [`StreamHealth`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StreamHealthVariant {
    /// Signal bars.
    #[default]
    Signal,
    /// Ink bars.
    Ink,
}

/// how the stream is holding up: the link bars with a health lamp, and the bitrate, frame rate, dropped frames and round trip.
#[component]
pub fn StreamHealth(props: StreamHealthProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            signal_bars().label(copy::HE_LINK()).value(props.bars).total(5).labels(split(copy::HE_BAR_WORDS())).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { StreamHealthVariant::Signal => SignalBarsVariant::Signal, StreamHealthVariant::Ink => SignalBarsVariant::Ink }))
                        )
                        .child(
                            led_indicator().label(copy::HE_HEALTH()).lit(Prop::bind(move || props.bars.get() >= 3)).on(copy::HE_GOOD()).off(copy::HE_POOR()).variant(LedIndicatorVariant::Signal).size(Size::Small)
                        )
                )
                .child(
                    kpi_strip().label(copy::HE_FIGURES()).items(split(copy::HE_NAMES())).values(props.figures).variant(KpiStripVariant::Strip)
                )
        })
    })
}
