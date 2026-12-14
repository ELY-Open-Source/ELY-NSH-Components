//! 2356 PowerPriceChart: power prices: the average, low and high, and each day's open, high, low and close as candles. (compose df1b3680)

use ely_nsh_base::{CandlestickChartVariant, KpiStripVariant, StackVariant, candlestick_chart, kpi_strip, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PowerPriceChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PowerPriceChartProps {
    /// The average, low and high.
    #[prop(default)]
    pub summary: Prop<Vec<SharedString>>,
    /// The days.
    #[prop(default)]
    pub days: Prop<Vec<SharedString>>,
    /// Each day: open, high, low and close.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// Candles or OHLC bars.
    #[prop(default)]
    pub variant: Prop<PowerPriceChartVariant>,
}

/// The looks of [`PowerPriceChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PowerPriceChartVariant {
    /// Candles.
    #[default]
    Candle,
    /// OHLC bars.
    Ohlc,
}

/// power prices: the average, low and high, and each day's open, high, low and close as candles.
#[component]
pub fn PowerPriceChart(props: PowerPriceChartProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::PP_SUMMARY()).items(split(copy::PP_ITEMS())).values(props.summary).variant(KpiStripVariant::Strip)
                )
                .child(
                    candlestick_chart().label(copy::PP_TITLE()).values(props.values).ticks(props.days).unit(copy::PP_UNIT()).legend(split(copy::PP_LEGEND()))
                        .variant(Prop::bind(move || match props.variant.get() { PowerPriceChartVariant::Candle => CandlestickChartVariant::Candle, PowerPriceChartVariant::Ohlc => CandlestickChartVariant::Ohlc }))
                )
        })
    })
}
