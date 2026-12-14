//! 2241 LineBalancing: balancing the line: each station's work content as a bar against the takt, the bottleneck named, and the balance efficiency. (compose 0b56c0d9)

use ely_nsh_base::{LedBarVariant, Size, StackVariant, label, led_bar, mono_readout, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LineBalancing`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LineBalancingProps {
    /// Each station.
    #[prop(default)]
    pub stations: Prop<Vec<SharedString>>,
    /// Each station's work content, in seconds.
    #[prop(default)]
    pub loads: Prop<Vec<f64>>,
    /// The takt time, in seconds.
    #[prop(default)]
    pub takt: Prop<f64>,
    /// Blocks or dots.
    #[prop(default)]
    pub variant: Prop<LineBalancingVariant>,
}

/// The looks of [`LineBalancing`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LineBalancingVariant {
    /// Blocks.
    #[default]
    Block,
    /// Dots.
    Dot,
}

/// balancing the line: each station's work content as a bar against the takt, the bottleneck named, and the balance efficiency.
#[component]
pub fn LineBalancing(props: LineBalancingProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let eff = move || { let n = props.loads.with(|l| l.len()) as f64; let max = props.loads.with(|l| l.iter().cloned().fold(0.0, f64::max)); if n == 0.0 || max == 0.0 { 0.0 } else { props.loads.with(|l| l.iter().sum::<f64>()) / (n * max) * 100.0 } };
            let neck = move || props.loads.with(|l| l.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).map(|(i, _)| i)).and_then(|i| props.stations.with(|s| s.get(i).cloned())).unwrap_or_default();
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            mono_readout().label(copy::LB_EFFICIENCY()).value(Prop::bind(move || SharedString::from(format!("{:.0}", eff())))).unit(copy::LB_PERCENT()).places(3u32)
                        )
                        .child(
                            label().text(copy::LB_NECK()).note(Prop::bind(neck))
                        )
                )
                .child(
                    dynamic(move || stack().variant(StackVariant::Column).children(props.stations.get().into_iter().enumerate().map(move |(i, s)| { let v = props.loads.with(|l| l.get(i).copied().unwrap_or(0.0));
                        led_bar().label(s).value((v / props.takt.get().max(1.0)).min(1.0) as f32).readout(copy::LB_READOUT()).segments(20u32).size(Size::Small)
                        .variant(match props.variant.get() { LineBalancingVariant::Block => LedBarVariant::Block, LineBalancingVariant::Dot => LedBarVariant::Dot }).into_element() }).collect::<Vec<_>>()))
                )
        })
    })
}
