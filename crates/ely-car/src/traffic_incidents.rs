//! 1641 TrafficIncidents: the incidents on the route: each road with what happened and the delay it adds. (compose eaaaed5c)

use ely_nsh_base::{ListVariant, list};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TrafficIncidents`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TrafficIncidentsProps {
    /// The road of each incident.
    #[prop(default)]
    pub roads: Prop<Vec<SharedString>>,
    /// What happened: 0 jam, 1 crash, 2 roadworks, 3 closure.
    #[prop(default)]
    pub kinds: Prop<Vec<u32>>,
    /// The delay each adds, in minutes.
    #[prop(default)]
    pub delays: Prop<Vec<u32>>,
    /// Rows or an index.
    #[prop(default)]
    pub variant: Prop<TrafficIncidentsVariant>,
}

/// The looks of [`TrafficIncidents`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TrafficIncidentsVariant {
    /// Rows.
    #[default]
    Rows,
    /// An index.
    Index,
}

/// the incidents on the route: each road with what happened and the delay it adds.
#[component]
pub fn TrafficIncidents(props: TrafficIncidentsProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let kinds = ely_nsh_base::copy::parts(copy::TF_KINDS()).into_iter().collect::<Vec<_>>();
            let lines = move || props.kinds.with(|k| props.delays.with(|d| k.iter().zip(d).map(|(k, d)| SharedString::from(copy::TF_LINE().replace("{kind}", &kinds[(*k as usize).min(3)]).replace("{n}", &d.to_string()))).collect::<Vec<_>>()));
            list().label(copy::TF_LABEL()).items(props.roads).descriptions(Prop::bind(lines)).empty(copy::TF_EMPTY())
                .variant(Prop::bind(move || match props.variant.get() { TrafficIncidentsVariant::Rows => ListVariant::Rows, TrafficIncidentsVariant::Index => ListVariant::Index }))
        })
    })
}
