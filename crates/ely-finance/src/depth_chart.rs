//! 0366 DepthChart: cumulative bid and ask depth as two areas meeting at the mid price, the mid on a readout. (compose b5d59089)

use ely_nsh_base::{LineChartVariant, PanelVariant, Size, line_chart, mono_readout, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DepthChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DepthChartProps {
    /// Cumulative bid size per tick, far to near.
    #[prop(default)]
    pub bids: Prop<Vec<f64>>,
    /// Cumulative ask size per tick, near to far.
    #[prop(default)]
    pub asks: Prop<Vec<f64>>,
    /// Price labels along the axis.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// The mid price, as the caller writes it.
    #[prop(default)]
    pub mid: Prop<SharedString>,
    /// Area or line.
    #[prop(default)]
    pub variant: Prop<DepthChartVariant>,
}

/// The looks of [`DepthChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DepthChartVariant {
    /// Filled areas.
    #[default]
    Area,
    /// Lines only.
    Line,
}

/// cumulative bid and ask depth as two areas meeting at the mid price, the mid on a readout.
#[component]
pub fn DepthChart(props: DepthChartProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let series: Vec<SharedString> = [copy::DC_BIDS(), copy::DC_ASKS()].map(SharedString::from).to_vec();
            let values = move || {
                let (b, a) = (props.bids.get(), props.asks.get());
                let n = b.len() + a.len();
                let mut bid = b.clone(); bid.resize(n, 0.0);
                let mut ask = vec![0.0; b.len()]; ask.extend(a);
                vec![bid, ask]
            };
            panel().title(copy::DC_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    mono_readout().label(copy::DC_MID()).value(props.mid).size(Size::Small)
                )
                .child(
                    line_chart().label(copy::DC_TITLE()).series(series).values(Prop::bind(values)).ticks(props.ticks).unit(copy::DC_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { DepthChartVariant::Area => LineChartVariant::Area, DepthChartVariant::Line => LineChartVariant::Line }))
                )
        })
    })
}
