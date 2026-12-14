//! 2375 SmartMeterCard: a smart meter: its number, the register reading, the signal strength, and a lamp while it reports. (compose df1b3680)

use ely_nsh_base::{CardVariant, LedIndicatorVariant, SegmentDisplayVariant, SignalBarsVariant, StackVariant, card, led_indicator, segment_display, signal_bars, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SmartMeterCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SmartMeterCardProps {
    /// The meter number.
    #[prop(default)]
    pub meter: Prop<SharedString>,
    /// The register reading, in kWh.
    #[prop(default)]
    pub reading: Prop<SharedString>,
    /// When it was last read.
    #[prop(default)]
    pub read: Prop<SharedString>,
    /// Signal bars lit, of five.
    #[prop(default)]
    pub bars: Prop<u32>,
    /// Reporting.
    #[prop(default)]
    pub connected: Prop<bool>,
    /// LEDs or an LCD.
    #[prop(default)]
    pub variant: Prop<SmartMeterCardVariant>,
}

/// The looks of [`SmartMeterCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SmartMeterCardVariant {
    /// LEDs.
    #[default]
    Led,
    /// An LCD.
    Lcd,
}

/// a smart meter: its number, the register reading, the signal strength, and a lamp while it reports.
#[component]
pub fn SmartMeterCard(props: SmartMeterCardProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(props.meter).meta(props.read).variant(CardVariant::Outline)
                .child(
                    segment_display().label(copy::SM_READING()).value(props.reading).unit(copy::SM_KWH()).places(8)
                        .variant(Prop::bind(move || match props.variant.get() { SmartMeterCardVariant::Led => SegmentDisplayVariant::Led, SmartMeterCardVariant::Lcd => SegmentDisplayVariant::Lcd }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            signal_bars().label(copy::SM_SIGNAL()).value(props.bars).total(5).labels(split(copy::SM_BARS())).variant(SignalBarsVariant::Signal)
                        )
                        .child(
                            led_indicator().label(copy::SM_LINK()).lit(props.connected).on(copy::SM_ONLINE()).off(copy::SM_OFFLINE()).variant(LedIndicatorVariant::Signal)
                        )
                )
        })
    })
}
