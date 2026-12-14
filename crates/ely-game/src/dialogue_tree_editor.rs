//! 2173 DialogueTreeEditor: writing branching dialogue: lines, choices, conditions and ends as nodes on a board, patched from one to the next, with the node count and a check for dead ends. (compose d6285785)

use ely_nsh_base::{ButtonVariant, CaptionVariant, HeadingVariant, NodeEditorEvent, NodeEditorVariant, Size, StackVariant, button, caption, heading, node_editor, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DialogueTreeEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DialogueTreeEditorProps {
    /// The conversation edited.
    #[prop(default)]
    pub conversation: Prop<SharedString>,
    /// How many nodes it holds.
    #[prop(default)]
    pub nodes: Prop<u32>,
    /// Nodes that lead nowhere.
    #[prop(default)]
    pub dead: Prop<u32>,
    /// Board or blueprint.
    #[prop(default)]
    pub variant: Prop<DialogueTreeEditorVariant>,
}

/// The looks of [`DialogueTreeEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DialogueTreeEditorVariant {
    /// A board.
    #[default]
    Board,
    /// A blueprint.
    Blueprint,
}

/// What a [`DialogueTreeEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DialogueTreeEditorEvent {
    /// Two nodes were patched: from and to.
    #[args(from, to)]
    Connect(u32, u32),
    /// The check key was pressed.
    Check,
}

/// writing branching dialogue: lines, choices, conditions and ends as nodes on a board, patched from one to the next, with the node count and a check for dead ends.
#[component]
pub fn DialogueTreeEditor(props: DialogueTreeEditorProps, cx: Scope<DialogueTreeEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.conversation).variant(HeadingVariant::Section)
                                .index(Prop::bind(move || SharedString::from(copy::DT_NODES().replace("{n}", &props.nodes.get().to_string()))))
                        )
                        .child(
                            button().label(copy::DT_CHECK()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(DialogueTreeEditorEvent::Check))
                        )
                )
                .child(
                    caption().variant(CaptionVariant::Note)
                        .text(Prop::bind(move || SharedString::from(if props.dead.get() == 0 { copy::DT_CLEAN().to_string() } else { copy::DT_DEAD().replace("{n}", &props.dead.get().to_string()) })))
                )
                .child(
                    node_editor().label(copy::DT_BOARD()).nodes(split(copy::DT_KINDS())).ports(split(copy::DT_PORTS())).labels(split(copy::DT_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { DialogueTreeEditorVariant::Board => NodeEditorVariant::Board, DialogueTreeEditorVariant::Blueprint => NodeEditorVariant::Blueprint }))
                        .on_connect(move |e: &NodeEditorEvent| if let NodeEditorEvent::Connect(a, _, b, _) = e { cx.emit(DialogueTreeEditorEvent::Connect(*a, *b)) })
                )
        })
    })
}
