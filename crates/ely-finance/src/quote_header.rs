//! 0361 QuoteHeader: an instrument's last price ticking with its change, the intraday trend drawing in and the session's open, high, low and volume. (compose b5d59089)

use ely_nsh_base::{NumberDisplayVariant, PanelVariant, Size, StackVariant, kpi_strip, number_display, panel, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`QuoteHeader`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QuoteHeaderProps {
    /// The ticker.
    #[prop(default)]
    pub symbol: Prop<SharedString>,
    /// The instrument's full name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Last, change in percent, open, high, low and volume.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// Intraday prices, oldest first.
    #[prop(default)]
    pub trend: Prop<Vec<f64>>,
    /// Ruled or ink panel.
    #[prop(default)]
    pub variant: Prop<QuoteHeaderVariant>,
    /// The readouts' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`QuoteHeader`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum QuoteHeaderVariant {
    /// A ruled panel on the page.
    #[default]
    Ruled,
    /// An inverted panel.
    Ink,
}

/// an instrument's last price ticking with its change, the intraday trend drawing in and the session's open, high, low and volume.
#[component]
pub fn QuoteHeader(props: QuoteHeaderProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = move |i: usize| props.values.with(|v| v.get(i).copied().unwrap_or_default());
            let stats: Vec<SharedString> = [copy::QH_OPEN(), copy::QH_HIGH(), copy::QH_LOW(), copy::QH_VOLUME()].map(SharedString::from).to_vec();
            panel().title(props.symbol).meta(props.name)
                .variant(Prop::bind(move || match props.variant.get() { QuoteHeaderVariant::Ruled => PanelVariant::Ruled, QuoteHeaderVariant::Ink => PanelVariant::Ink }))
                .child(
                    stack().variant(StackVariant::Row).size(props.size)
                        .child(
                            number_display().label(copy::QH_LAST()).value(Prop::bind(move || at(0))).decimals(2u32).size(Size::Large)
                        )
                        .child(
                            number_display().label(copy::QH_CHANGE()).value(Prop::bind(move || at(1))).decimals(2u32).unit(copy::QH_PERCENT()).variant(NumberDisplayVariant::Delta).size(props.size)
                        )
                        .child(
                            sparkline().label(copy::QH_TREND()).values(props.trend).size(props.size)
                        )
                )
                .child(
                    kpi_strip().label(copy::QH_SESSION()).items(stats)
                        .values(Prop::bind(move || (2..6).map(|i| SharedString::from(format!("{:.2}", at(i)))).collect::<Vec<_>>()))
                )
        })
    })
}
