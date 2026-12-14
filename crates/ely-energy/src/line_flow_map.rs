//! 2305 LineFlowMap: power flows: the flows between buses as bands, a lamp once a line runs past its limit, and each line's flow and loading. (compose df1b3680)

use ely_nsh_base::{LedIndicatorVariant, SankeyChartVariant, Size, StackVariant, data_table, led_indicator, sankey_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LineFlowMap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LineFlowMapProps {
    /// The buses.
    #[prop(default)]
    pub buses: Prop<Vec<SharedString>>,
    /// Each line: from bus, to bus and flow.
    #[prop(default)]
    pub flows: Prop<Vec<Vec<f64>>>,
    /// Each line's limit.
    #[prop(default)]
    pub limits: Prop<Vec<f64>>,
    /// Flows or ruled.
    #[prop(default)]
    pub variant: Prop<LineFlowMapVariant>,
}

/// The looks of [`LineFlowMap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LineFlowMapVariant {
    /// Flows.
    #[default]
    Flow,
    /// Ruled.
    Ruled,
}

/// What a [`LineFlowMap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LineFlowMapEvent {
    /// A line was opened.
    #[args(line)]
    Open(u32),
}

/// power flows: the flows between buses as bands, a lamp once a line runs past its limit, and each line's flow and loading.
#[component]
pub fn LineFlowMap(props: LineFlowMapProps, cx: Scope<LineFlowMapEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let loading = move || props.flows.with(|f| f.iter().enumerate().map(|(i, l)| { let cap = props.limits.with(|c| c.get(i).copied().unwrap_or(0.0)); if cap <= 0.0 { 0.0 } else { l.get(2).copied().unwrap_or(0.0) / cap * 100.0 } }).collect::<Vec<_>>());
            let name = move |i: Option<&f64>| props.buses.with(|b| i.and_then(|x| b.get(*x as usize)).cloned().unwrap_or_default());
            let rows = move || { let load = loading(); props.flows.with(|f| f.iter().enumerate().map(|(i, l)| vec![
              SharedString::from(format!("{}{}{}", name(l.first()), copy::LM_TO(), name(l.get(1)))), SharedString::from(format!("{:.0}", l.get(2).copied().unwrap_or(0.0))), SharedString::from(format!("{:.0}%", load[i]))]).collect::<Vec<_>>()) };
            stack().variant(StackVariant::Column)
                .child(
                    sankey_chart().label(copy::LM_TITLE()).nodes(props.buses).links(props.flows).unit(copy::LM_MW())
                        .variant(Prop::bind(move || match props.variant.get() { LineFlowMapVariant::Flow => SankeyChartVariant::Flow, LineFlowMapVariant::Ruled => SankeyChartVariant::Ruled }))
                )
                .child(
                    led_indicator().label(copy::LM_OVERLOAD()).lit(Prop::bind(move || loading().iter().any(|v| *v > 100.0))).on(copy::LM_YES()).off(copy::LM_NO()).variant(LedIndicatorVariant::Accent)
                )
                .child(
                    data_table().label(copy::LM_LINES()).columns(split(copy::LM_COLUMNS())).rows(Prop::bind(rows)).empty(copy::LM_EMPTY()).sort(copy::LM_SORT()).size(Size::Small)
                        .on_select(move |i: &u32| cx.emit(LineFlowMapEvent::Open(*i)))
                )
        })
    })
}
