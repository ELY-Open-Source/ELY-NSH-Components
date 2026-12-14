//! 0453 LiquidityRiskPanel: how fast the book could be sold: value by days to liquidate as a histogram, the share sellable in a day on a ring. (compose b5d59089)

use ely_nsh_base::{BarChartVariant, PanelVariant, ProgressRingVariant, StackVariant, bar_chart, panel, progress_ring, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LiquidityRiskPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LiquidityRiskPanelProps {
    /// Days-to-liquidate bucket labels.
    #[prop(default)]
    pub buckets: Prop<Vec<SharedString>>,
    /// Book value per bucket, percent.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// Ruled or inset panel.
    #[prop(default)]
    pub variant: Prop<LiquidityRiskPanelVariant>,
}

/// The looks of [`LiquidityRiskPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LiquidityRiskPanelVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An inset panel.
    Inset,
}

/// how fast the book could be sold: value by days to liquidate as a histogram, the share sellable in a day on a ring.
#[component]
pub fn LiquidityRiskPanel(props: LiquidityRiskPanelProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            panel().title(copy::LR_TITLE())
                .variant(Prop::bind(move || match props.variant.get() { LiquidityRiskPanelVariant::Ruled => PanelVariant::Ruled, LiquidityRiskPanelVariant::Inset => PanelVariant::Inset }))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            progress_ring().label(copy::LR_ONE_DAY()).format(copy::LR_FORMAT()).variant(ProgressRingVariant::Segments)
                                .value(Prop::bind(move || props.values.with(|v| v.first().copied().unwrap_or_default() / 100.0)))
                        )
                        .child(
                            bar_chart().label(copy::LR_TITLE()).series(vec![SharedString::from(copy::LR_SERIES())]).categories(props.buckets).unit(copy::LR_UNIT()).variant(BarChartVariant::Histogram)
                                .values(Prop::bind(move || props.values.with(|v| v.iter().map(|x| vec![*x]).collect::<Vec<_>>())))
                        )
                )
        })
    })
}
