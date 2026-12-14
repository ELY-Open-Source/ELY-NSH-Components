//! 0369 KlinePanel: candles over volume bars, the interval on a segmented switch and the legend toggling series. (compose b5d59089)

use ely_nsh_base::{BarChartVariant, CandlestickChartVariant, PanelVariant, SegmentedControlVariant, Size, bar_chart, candlestick_chart, panel, segmented_control};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`KlinePanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct KlinePanelProps {
    /// Open, high, low and close per bar.
    #[prop(default)]
    pub candles: Prop<Vec<Vec<f64>>>,
    /// Volume per bar.
    #[prop(default)]
    pub volume: Prop<Vec<f64>>,
    /// Time labels.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// The interval index.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Candles or OHLC bars.
    #[prop(default)]
    pub variant: Prop<KlinePanelVariant>,
}

/// The looks of [`KlinePanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum KlinePanelVariant {
    /// Filled candles.
    #[default]
    Candle,
    /// OHLC bars.
    Ohlc,
}

/// What a [`KlinePanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KlinePanelEvent {
    /// Another interval was chosen.
    #[args(index)]
    Interval(u32),
}

/// candles over volume bars, the interval on a segmented switch and the legend toggling series.
#[component]
pub fn KlinePanel(props: KlinePanelProps, cx: Scope<KlinePanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let interval = signal(0u32);
            effect(move || interval.set(props.value.get()));
            let intervals: Vec<SharedString> = [copy::KL_1M(), copy::KL_5M(), copy::KL_1H(), copy::KL_1D()].map(SharedString::from).to_vec();
            let legend: Vec<SharedString> = [copy::KL_UP(), copy::KL_DOWN()].map(SharedString::from).to_vec();
            let volume_series: Vec<SharedString> = vec![copy::KL_VOLUME().into()];
            panel().title(copy::KL_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    segmented_control().label(copy::KL_INTERVAL()).items(intervals).value(Prop::bind(move || interval.get())).variant(SegmentedControlVariant::Solid).size(Size::Small)
                        .on_change(move |i: &u32| { interval.set(*i); cx.emit(KlinePanelEvent::Interval(*i)); })
                )
                .child(
                    candlestick_chart().label(copy::KL_TITLE()).values(props.candles).ticks(props.ticks).unit(copy::KL_UNIT()).legend(legend)
                        .variant(Prop::bind(move || match props.variant.get() { KlinePanelVariant::Candle => CandlestickChartVariant::Candle, KlinePanelVariant::Ohlc => CandlestickChartVariant::Ohlc }))
                )
                .child(
                    bar_chart().label(copy::KL_VOLUME()).series(volume_series).categories(props.ticks).variant(BarChartVariant::Histogram)
                        .values(Prop::bind(move || vec![props.volume.get()]))
                )
        })
    })
}
