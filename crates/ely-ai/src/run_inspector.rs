//! 2612 RunInspector: one workflow run: the nodes it passed in order with their times, the output of the node picked, and the run's total time. (compose 56501100)

use ely_nsh_base::{JsonViewerVariant, MonoReadoutVariant, Size, StackVariant, TimelineVariant, json_viewer, mono_readout, stack, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RunInspector`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RunInspectorProps {
    /// The nodes in run order.
    #[prop(default)]
    pub nodes: Prop<Vec<SharedString>>,
    /// How long each took.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Each node's output as JSON.
    #[prop(default)]
    pub outputs: Prop<Vec<SharedString>>,
    /// The run's total time.
    #[prop(default)]
    pub total: Prop<SharedString>,
    /// A rail or a ledger.
    #[prop(default)]
    pub variant: Prop<RunInspectorVariant>,
}

/// The looks of [`RunInspector`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RunInspectorVariant {
    /// A rail.
    #[default]
    Rail,
    /// A ledger.
    Ledger,
}

/// one workflow run: the nodes it passed in order with their times, the output of the node picked, and the run's total time.
#[component]
pub fn RunInspector(props: RunInspectorProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let pick = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    mono_readout().label(copy::RI_TOTAL()).value(props.total).places(7u32).variant(MonoReadoutVariant::Frame).size(Size::Small)
                )
                .child(
                    timeline().label(copy::RI_TITLE()).events(props.nodes).times(props.times).now(copy::RI_PICKED()).current(Prop::bind(move || pick.get()))
                        .variant(Prop::bind(move || match props.variant.get() { RunInspectorVariant::Rail => TimelineVariant::Rail, RunInspectorVariant::Ledger => TimelineVariant::Ledger }))
                        .on_select(move |i: &u32| pick.set(*i))
                )
                .child(
                    json_viewer().label(copy::RI_OUTPUT()).expand(copy::RI_EXPAND()).collapse(copy::RI_COLLAPSE()).copy(copy::RI_COPY()).copied(copy::RI_COPIED()).variant(JsonViewerVariant::Tree)
                        .source(Prop::bind(move || props.outputs.with(|o| o.get(pick.get() as usize).cloned().unwrap_or_default())))
                )
        })
    })
}
