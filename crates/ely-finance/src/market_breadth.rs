//! 0373 MarketBreadth: advancers against decliners on a split bar, new highs and lows as a gauge, the counts in a strip. (compose b5d59089)

use ely_nsh_base::{GaugeChartVariant, PanelVariant, ProgressBarVariant, Size, StackVariant, gauge_chart, kpi_strip, panel, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MarketBreadth`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MarketBreadthProps {
    /// Advancers, decliners, unchanged, new highs and new lows.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// Fill or cell bar.
    #[prop(default)]
    pub variant: Prop<MarketBreadthVariant>,
    /// The bar size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`MarketBreadth`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MarketBreadthVariant {
    /// A filled bar.
    #[default]
    Fill,
    /// A cell bar.
    Cells,
}

/// advancers against decliners on a split bar, new highs and lows as a gauge, the counts in a strip.
#[component]
pub fn MarketBreadth(props: MarketBreadthProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = move |i: usize| props.values.with(|v| v.get(i).copied().unwrap_or_default());
            let items: Vec<SharedString> = [copy::MB_ADVANCING(), copy::MB_DECLINING(), copy::MB_UNCHANGED()].map(SharedString::from).to_vec();
            let marks: Vec<SharedString> = [copy::MB_LOWS(), copy::MB_HIGHS()].map(SharedString::from).to_vec();
            panel().title(copy::MB_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    progress_bar().label(copy::MB_RATIO()).format(copy::MB_FORMAT()).size(props.size)
                        .value(Prop::bind(move || { let t = at(0) + at(1); if t > 0.0 { at(0) / t } else { 0.0 } }))
                        .variant(Prop::bind(move || match props.variant.get() { MarketBreadthVariant::Fill => ProgressBarVariant::Fill, MarketBreadthVariant::Cells => ProgressBarVariant::Cells }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            kpi_strip().label(copy::MB_COUNTS()).items(items).values(Prop::bind(move || (0..3).map(|i| SharedString::from(format!("{}", at(i)))).collect::<Vec<_>>()))
                        )
                        .child(
                            gauge_chart().label(copy::MB_HIGHS_LOWS()).value(Prop::bind(move || at(3))).max(Prop::bind(move || (at(3) + at(4)).max(1.0))).marks(marks).variant(GaugeChartVariant::Meter).size(Size::Small)
                        )
                )
        })
    })
}
