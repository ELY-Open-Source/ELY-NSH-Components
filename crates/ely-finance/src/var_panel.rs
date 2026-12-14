//! 0438 VarPanel: value at risk at a chosen confidence and horizon read off the P&L distribution, the cut drawn as the histogram's tail. (compose b5d59089)

use ely_nsh_base::{BarChartVariant, PanelVariant, Size, StackVariant, bar_chart, number_display, panel, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VarPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VarPanelProps {
    /// Simulated daily P&L, one per scenario.
    #[prop(default)]
    pub pnl: Prop<Vec<f64>>,
    /// Bin labels for the histogram.
    #[prop(default)]
    pub bins: Prop<Vec<SharedString>>,
    /// Ruled or ink panel.
    #[prop(default)]
    pub variant: Prop<VarPanelVariant>,
}

/// The looks of [`VarPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VarPanelVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An inverted panel.
    Ink,
}

/// value at risk at a chosen confidence and horizon read off the P&L distribution, the cut drawn as the histogram's tail.
#[component]
pub fn VarPanel(props: VarPanelProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let confidence = signal(0u32);
            let horizon = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let var = move || { let mut p = props.pnl.get(); p.sort_by(|a, b| a.total_cmp(b));
                let q = if confidence.get() == 0 { 0.05 } else { 0.01 };
                let cut = p.get(((p.len() as f64) * q) as usize).copied().unwrap_or_default();
                -cut * if horizon.get() == 0 { 1.0 } else { 10f64.sqrt() } };
            let counts = move || { let p = props.pnl.get(); let n = props.bins.with(Vec::len).max(1);
                let (lo, hi) = p.iter().fold((f64::MAX, f64::MIN), |(l, h), v| (l.min(*v), h.max(*v)));
                let w = ((hi - lo) / n as f64).max(f64::EPSILON);
                let mut c = vec![0.0; n]; for v in p { c[(((v - lo) / w) as usize).min(n - 1)] += 1.0; } c };
            panel().title(copy::VR_TITLE())
                .variant(Prop::bind(move || match props.variant.get() { VarPanelVariant::Ruled => PanelVariant::Ruled, VarPanelVariant::Ink => PanelVariant::Ink }))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segmented_control().label(copy::VR_CONFIDENCE()).items(split(copy::VR_CONFIDENCES())).value(Prop::bind(move || confidence.get())).size(Size::Small).on_change(move |i: &u32| confidence.set(*i))
                        )
                        .child(
                            segmented_control().label(copy::VR_HORIZON()).items(split(copy::VR_HORIZONS())).value(Prop::bind(move || horizon.get())).size(Size::Small).on_change(move |i: &u32| horizon.set(*i))
                        )
                )
                .child(
                    number_display().label(copy::VR_VAR()).value(Prop::bind(var)).decimals(0u32).size(Size::Large)
                )
                .child(
                    bar_chart().label(copy::VR_DISTRIBUTION()).series(split(copy::VR_SERIES())).categories(props.bins).values(Prop::bind(move || counts().into_iter().map(|c| vec![c]).collect::<Vec<_>>())).unit(copy::VR_UNIT()).variant(BarChartVariant::Histogram)
                )
        })
    })
}
