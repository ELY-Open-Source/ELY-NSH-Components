//! 1240 NodePoolPanel: a cluster's node pools: the pools with machine type and size, then for the chosen pool its node count, an autoscale switch, the autoscale bounds on a two-thumb slider, and a save key. (compose 82517136)

use ely_nsh_base::{ButtonVariant, ListVariant, NumberFieldVariant, NumberRange, PanelVariant, Size, SliderVariant, button, list, number_field, panel, slider, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NodePoolPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NodePoolPanelProps {
    /// The node pools.
    #[prop(default)]
    pub pools: Prop<Vec<SharedString>>,
    /// Each pool's machine type.
    #[prop(default)]
    pub machines: Prop<Vec<SharedString>>,
    /// Each pool's node count.
    #[prop(default)]
    pub counts: Prop<Vec<u32>>,
    /// The most nodes a pool may have.
    #[prop(default)]
    pub limit: Prop<u32>,
    /// Ruled or inset panel.
    #[prop(default)]
    pub variant: Prop<NodePoolPanelVariant>,
}

/// The looks of [`NodePoolPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NodePoolPanelVariant {
    /// Ruled.
    #[default]
    Ruled,
    /// Inset.
    Inset,
}

/// What a [`NodePoolPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NodePoolPanelEvent {
    /// A pool's size was saved.
    #[args(pool, nodes, autoscale, min, max)]
    Save(u32, u32, bool, u32, u32),
}

/// a cluster's node pools: the pools with machine type and size, then for the chosen pool its node count, an autoscale switch, the autoscale bounds on a two-thumb slider, and a save key.
#[component]
pub fn NodePoolPanel(props: NodePoolPanelProps, cx: Scope<NodePoolPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            let nodes = signal(props.counts.get_untracked().first().copied().unwrap_or(1) as f64);
            let auto = signal(false);
            let bounds = signal(vec![1.0f64, 5.0]);
            panel().title(copy::NP_TITLE()).meta(Prop::bind(move || SharedString::from(copy::NP_COUNT().replace("{n}", &props.pools.with(|p| p.len()).to_string()))))
                .variant(Prop::bind(move || match props.variant.get() { NodePoolPanelVariant::Ruled => PanelVariant::Ruled, NodePoolPanelVariant::Inset => PanelVariant::Inset }))
                .child(
                    list().label(copy::NP_POOLS()).items(props.pools).empty(copy::NP_NONE()).variant(ListVariant::Rows).size(Size::Small)
                        .descriptions(Prop::bind(move || props.machines.with(|m| props.counts.with(|c| (0..m.len()).map(|i| SharedString::from(copy::NP_LINE().replace("{type}", &m[i]).replace("{n}", &c.get(i).copied().unwrap_or(0).to_string()))).collect::<Vec<_>>()))))
                        .on_select(move |i: &u32| { at.set(*i); nodes.set(props.counts.with(|c| c.get(*i as usize).copied().unwrap_or(1)) as f64) })
                )
                .child(
                    number_field().label(copy::NP_NODES()).hint(copy::NP_NODES_HINT()).value(Prop::bind(move || nodes.get())).range(Prop::bind(move || NumberRange::new(0.0, props.limit.get().max(1) as f64, 1.0))).variant(NumberFieldVariant::Stepper).size(Size::Small)
                        .on_change(move |v: &f64| nodes.set(*v))
                )
                .child(
                    switch().label(copy::NP_AUTO()).hint(copy::NP_AUTO_HINT()).on(copy::NP_ON()).off(copy::NP_OFF()).checked(Prop::bind(move || auto.get())).size(Size::Small).on_change(move |v: &bool| auto.set(*v))
                )
                .child(
                    slider().label(copy::NP_BOUNDS()).value(Prop::bind(move || bounds.get())).range(Prop::bind(move || NumberRange::new(0.0, props.limit.get().max(1) as f64, 1.0))).format(copy::NP_FORMAT()).thumbs(Prop::bind(move || ely_nsh_base::copy::parts(copy::NP_THUMBS()).into_iter().map(SharedString::from).collect::<Vec<_>>()))
                        .variant(SliderVariant::Range).size(Size::Small).on_change(move |v: &Vec<f64>| bounds.set(v.clone()))
                )
                .child(
                    button().label(copy::NP_SAVE()).variant(ButtonVariant::Primary).size(Size::Small)
                        .on_press(move || { let b = bounds.get(); cx.emit(NodePoolPanelEvent::Save(at.get(), nodes.get() as u32, auto.get(), b.first().copied().unwrap_or(0.0) as u32, b.get(1).copied().unwrap_or(0.0) as u32)) })
                )
        })
    })
}
