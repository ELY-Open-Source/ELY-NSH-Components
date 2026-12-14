//! 1587 AutomationFlow: an automation drawn as a flow: trigger, condition, delay and action blocks wired in a chain, with how many blocks and wires it has. (compose 7fde77d6)

use ely_nsh_base::{CaptionVariant, HeadingVariant, NodeEditorEvent, NodeEditorVariant, StackVariant, caption, heading, node_editor, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AutomationFlow`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AutomationFlowProps {
    /// A board or blueprint.
    #[prop(default)]
    pub variant: Prop<AutomationFlowVariant>,
}

/// The looks of [`AutomationFlow`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AutomationFlowVariant {
    /// A board.
    #[default]
    Board,
    /// A blueprint.
    Blueprint,
}

/// What a [`AutomationFlow`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AutomationFlowEvent {
    /// The flow changed: how many blocks it has.
    #[args(blocks)]
    Change(u32),
}

/// an automation drawn as a flow: trigger, condition, delay and action blocks wired in a chain, with how many blocks and wires it has.
#[component]
pub fn AutomationFlow(props: AutomationFlowProps, cx: Scope<AutomationFlowEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shape = signal((4u32, 3u32));
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::AF_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    node_editor().label(copy::AF_TITLE()).nodes(split(copy::AF_BLOCKS())).ports(split(copy::AF_PORTS())).labels(split(copy::AF_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { AutomationFlowVariant::Board => NodeEditorVariant::Board, AutomationFlowVariant::Blueprint => NodeEditorVariant::Blueprint }))
                        .on_change(move |e: &NodeEditorEvent| if let NodeEditorEvent::Change(n, w) = e { shape.set((*n, *w)); cx.emit(AutomationFlowEvent::Change(*n)) })
                )
                .child(
                    caption().text(Prop::bind(move || { let (n, w) = shape.get(); SharedString::from(copy::AF_COUNT().replace("{n}", &n.to_string()).replace("{w}", &w.to_string())) })).variant(CaptionVariant::Note)
                )
        })
    })
}
