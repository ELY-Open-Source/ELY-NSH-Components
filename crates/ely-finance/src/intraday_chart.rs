//! 0368 IntradayChart: the day's price against its VWAP, the last price on a readout and the range picked on a segmented switch. (compose b5d59089)

use ely_nsh_base::{LineChartVariant, PanelVariant, Size, StackVariant, line_chart, number_display, panel, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`IntradayChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct IntradayChartProps {
    /// Prices through the session.
    #[prop(default)]
    pub prices: Prop<Vec<f64>>,
    /// The volume-weighted average through the session.
    #[prop(default)]
    pub vwap: Prop<Vec<f64>>,
    /// Time labels.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// The range: day or five days.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Line or area.
    #[prop(default)]
    pub variant: Prop<IntradayChartVariant>,
}

/// The looks of [`IntradayChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IntradayChartVariant {
    /// Lines.
    #[default]
    Line,
    /// The price filled.
    Area,
}

/// What a [`IntradayChart`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IntradayChartEvent {
    /// Another range was chosen.
    #[args(index)]
    Range(u32),
}

/// the day's price against its VWAP, the last price on a readout and the range picked on a segmented switch.
#[component]
pub fn IntradayChart(props: IntradayChartProps, cx: Scope<IntradayChartEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let range = signal(0u32);
            effect(move || range.set(props.value.get()));
            let ranges: Vec<SharedString> = [copy::ID_DAY(), copy::ID_WEEK()].map(SharedString::from).to_vec();
            let series: Vec<SharedString> = [copy::ID_PRICE(), copy::ID_VWAP()].map(SharedString::from).to_vec();
            let last = move || props.prices.with(|p| p.last().copied().unwrap_or_default());
            panel().title(copy::ID_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_display().label(copy::ID_LAST()).value(Prop::bind(last)).decimals(2u32)
                        )
                        .child(
                            segmented_control().label(copy::ID_RANGE()).items(ranges).value(Prop::bind(move || range.get())).size(Size::Small)
                                .on_change(move |i: &u32| { range.set(*i); cx.emit(IntradayChartEvent::Range(*i)); })
                        )
                )
                .child(
                    line_chart().label(copy::ID_TITLE()).series(series).ticks(props.ticks).unit(copy::ID_UNIT())
                        .values(Prop::bind(move || vec![props.prices.get(), props.vwap.get()]))
                        .variant(Prop::bind(move || match props.variant.get() { IntradayChartVariant::Line => LineChartVariant::Line, IntradayChartVariant::Area => LineChartVariant::Area }))
                )
        })
    })
}
