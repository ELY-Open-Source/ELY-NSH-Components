//! 1413 NodeGraph: the grade as a node graph: correctors patched in a chain to drag and cable, with the count of nodes and links. (compose dd463052)

use ely_nsh_base::{NodeEditorEvent, NodeEditorVariant, StackVariant, TextVariant, node_editor, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NodeGraph`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NodeGraphProps {
    /// The node kinds the add key cycles through.
    #[prop(default)]
    pub nodes: Prop<Vec<SharedString>>,
    /// Board or blueprint.
    #[prop(default)]
    pub variant: Prop<NodeGraphVariant>,
}

/// The looks of [`NodeGraph`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NodeGraphVariant {
    /// A board.
    #[default]
    Board,
    /// A blueprint.
    Blueprint,
}

/// What a [`NodeGraph`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NodeGraphEvent {
    /// A link was patched.
    #[args(from, output, to, input)]
    Connect(u32, u32, u32, u32),
    /// The graph changed.
    #[args(nodes, links)]
    Change(u32, u32),
}

/// the grade as a node graph: correctors patched in a chain to drag and cable, with the count of nodes and links.
#[component]
pub fn NodeGraph(props: NodeGraphProps, cx: Scope<NodeGraphEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let counts = signal((props.nodes.with_untracked(|n| n.len() as u32), props.nodes.with_untracked(|n| n.len().saturating_sub(1) as u32)));
            let readout = move || { let (n, l) = counts.get(); SharedString::from(copy::NG_COUNT().replace("{nodes}", &n.to_string()).replace("{links}", &l.to_string())) };
            stack().variant(StackVariant::Column)
                .child(
                    node_editor().label(copy::NG_LABEL()).nodes(props.nodes).ports(split(copy::NG_PORTS())).labels(split(copy::NG_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { NodeGraphVariant::Board => NodeEditorVariant::Board, NodeGraphVariant::Blueprint => NodeEditorVariant::Blueprint }))
                        .on_connect(move |e: &NodeEditorEvent| if let NodeEditorEvent::Connect(a, b, c, d) = e { cx.emit(NodeGraphEvent::Connect(*a, *b, *c, *d)) })
                        .on_change(move |e: &NodeEditorEvent| if let NodeEditorEvent::Change(n, l) = e { counts.set((*n, *l)); cx.emit(NodeGraphEvent::Change(*n, *l)) })
                )
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(readout))
                )
        })
    })
}
