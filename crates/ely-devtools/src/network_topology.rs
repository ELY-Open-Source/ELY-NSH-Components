//! 1250 NetworkTopology: a cloud network laid out as an outline: counts of networks, subnets and hosts, every network, subnet and host with its address range and zone, and the chosen row's facts. (compose 82517136)

use ely_nsh_base::{DescriptionListVariant, KpiStripVariant, StackVariant, TreeTableVariant, description_list, kpi_strip, stack, tree_table};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NetworkTopology`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NetworkTopologyProps {
    /// The networks, subnets and hosts, in outline order.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each row's depth: 0 a network, 1 a subnet, 2 a host.
    #[prop(default)]
    pub depths: Prop<Vec<u32>>,
    /// Each row's address or range.
    #[prop(default)]
    pub cidrs: Prop<Vec<SharedString>>,
    /// Each row's zone.
    #[prop(default)]
    pub zones: Prop<Vec<SharedString>>,
    /// A table or an outline.
    #[prop(default)]
    pub variant: Prop<NetworkTopologyVariant>,
}

/// The looks of [`NetworkTopology`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NetworkTopologyVariant {
    /// A table.
    #[default]
    Table,
    /// An outline.
    Outline,
}

/// What a [`NetworkTopology`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NetworkTopologyEvent {
    /// A row was picked.
    #[args(row)]
    Select(u32),
}

/// a cloud network laid out as an outline: counts of networks, subnets and hosts, every network, subnet and host with its address range and zone, and the chosen row's facts.
#[component]
pub fn NetworkTopology(props: NetworkTopologyProps, cx: Scope<NetworkTopologyEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0usize);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let pick = |v: &Vec<SharedString>, i: usize| v.get(i).cloned().unwrap_or_default();
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::NT_STATS()).items(split(copy::NT_STAT_NAMES())).variant(KpiStripVariant::Strip)
                        .values(Prop::bind(move || props.depths.with(|d| (0..3).map(|k| SharedString::from(d.iter().filter(|x| **x == k).count().to_string())).collect::<Vec<_>>())))
                )
                .child(
                    tree_table().label(copy::NT_LABEL()).columns(split(copy::NT_COLUMNS())).depths(props.depths)
                        .rows(Prop::bind(move || props.names.with(|n| props.cidrs.with(|c| props.zones.with(|z| (0..n.len()).map(|i| vec![n[i].clone(), pick(c, i), pick(z, i)]).collect::<Vec<_>>())))))
                        .variant(Prop::bind(move || match props.variant.get() { NetworkTopologyVariant::Table => TreeTableVariant::Table, NetworkTopologyVariant::Outline => TreeTableVariant::Outline }))
                        .on_select(move |i: &u32| { at.set(*i as usize); cx.emit(NetworkTopologyEvent::Select(*i)) })
                )
                .child(
                    description_list().title(Prop::bind(move || props.names.with(|n| pick(n, at.get())))).terms(split(copy::NT_TERMS())).variant(DescriptionListVariant::Cells)
                        .details(Prop::bind(move || vec![props.cidrs.with(|c| pick(c, at.get())), props.zones.with(|z| pick(z, at.get())), SharedString::from(ely_nsh_base::copy::parts(copy::NT_KINDS()).into_iter().nth(props.depths.with(|d| d.get(at.get()).copied().unwrap_or(0)).min(2) as usize).unwrap_or_default())]))
                )
        })
    })
}
