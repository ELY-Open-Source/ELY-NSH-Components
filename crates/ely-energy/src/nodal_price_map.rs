//! 2362 NodalPriceMap: nodal prices: each node placed on the network and sized by its price, and the dearest nodes in a table to open. (compose df1b3680)

use ely_nsh_base::{ScatterChartVariant, Size, StackVariant, data_table, scatter_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NodalPriceMap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NodalPriceMapProps {
    /// Each node.
    #[prop(default)]
    pub nodes: Prop<Vec<SharedString>>,
    /// Each node: zone, east, north and price.
    #[prop(default)]
    pub points: Prop<Vec<Vec<f64>>>,
    /// Bubbles or dots.
    #[prop(default)]
    pub variant: Prop<NodalPriceMapVariant>,
}

/// The looks of [`NodalPriceMap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NodalPriceMapVariant {
    /// Bubbles.
    #[default]
    Bubble,
    /// Dots.
    Scatter,
}

/// What a [`NodalPriceMap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NodalPriceMapEvent {
    /// A node was opened.
    #[args(node)]
    Open(u32),
}

/// nodal prices: each node placed on the network and sized by its price, and the dearest nodes in a table to open.
#[component]
pub fn NodalPriceMap(props: NodalPriceMapProps, cx: Scope<NodalPriceMapEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let dear = move || { let mut v = props.points.with(|p| p.iter().enumerate().map(|(i, x)| (i, x.get(3).copied().unwrap_or(0.0))).collect::<Vec<_>>()); v.sort_by(|a, b| b.1.total_cmp(&a.1)); v.truncate(5); v };
            stack().variant(StackVariant::Column)
                .child(
                    scatter_chart().label(copy::NP_TITLE()).series(split(copy::NP_ZONES())).points(props.points).units(split(copy::NP_UNITS()))
                        .variant(Prop::bind(move || match props.variant.get() { NodalPriceMapVariant::Bubble => ScatterChartVariant::Bubble, NodalPriceMapVariant::Scatter => ScatterChartVariant::Scatter }))
                )
                .child(
                    data_table().label(copy::NP_DEAREST()).columns(split(copy::NP_COLUMNS())).empty(copy::NP_EMPTY()).sort(copy::NP_SORT()).size(Size::Small)
                        .rows(Prop::bind(move || dear().into_iter().map(|(i, p)| vec![props.nodes.with(|n| n.get(i).cloned().unwrap_or_default()), SharedString::from(format!("{p:.2}"))]).collect::<Vec<_>>()))
                        .on_select(move |i: &u32| if let Some((n, _)) = dear().get(*i as usize) { cx.emit(NodalPriceMapEvent::Open(*n as u32)) })
                )
        })
    })
}
