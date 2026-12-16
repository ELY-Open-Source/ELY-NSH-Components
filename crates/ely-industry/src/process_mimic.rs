//! 2185 ProcessMimic: the process as a flow diagram: each unit with the flows between them, and a status strip naming each unit's state. (compose 247baaca)

use ely_nsh_base::{SankeyChartVariant, StackVariant, StatusBarVariant, sankey_chart, stack, status_bar};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ProcessMimic`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ProcessMimicProps {
    /// Each process unit.
    #[prop(default)]
    pub units: Prop<Vec<SharedString>>,
    /// Flow from each unit to each unit.
    #[prop(default)]
    pub flows: Prop<Vec<Vec<f64>>>,
    /// Each unit's state.
    #[prop(default)]
    pub states: Prop<Vec<SharedString>>,
    /// Flow bands or ruled.
    #[prop(default)]
    pub variant: Prop<ProcessMimicVariant>,
}

/// The looks of [`ProcessMimic`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProcessMimicVariant {
    /// Flow bands.
    #[default]
    Flow,
    /// Ruled bands.
    Ruled,
}

/// What a [`ProcessMimic`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ProcessMimicEvent {
    /// A unit was opened.
    #[args(unit)]
    Inspect(u32),
}

/// the process as a flow diagram: each unit with the flows between them, and a status strip naming each unit's state.
#[component]
pub fn ProcessMimic(props: ProcessMimicProps, cx: Scope<ProcessMimicEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let links = move || props.flows.with(|m| m.iter().enumerate().flat_map(|(i, row)| row.iter().enumerate().filter(|(_, v)| **v > 0.0).map(move |(j, v)| vec![i as f64, j as f64, *v])).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    sankey_chart().label(copy::PM_TITLE()).nodes(props.units).links(Prop::bind(links)).unit(copy::PM_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { ProcessMimicVariant::Flow => SankeyChartVariant::Flow, ProcessMimicVariant::Ruled => SankeyChartVariant::Ruled }))
                )
                .child(
                    status_bar().label(copy::PM_STATUS()).items(props.units).values(props.states).variant(StatusBarVariant::Ink).on_select(move |i: &u32| cx.emit(ProcessMimicEvent::Inspect(*i)))
                )
        })
    })
}
