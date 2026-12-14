//! 2299 GridSingleLine: the single-line diagram: the buses patched on a board, a link drawn between two of them, and each bus with its voltage. (compose df1b3680)

use ely_nsh_base::{DescriptionListVariant, NodeEditorEvent, NodeEditorVariant, StackVariant, description_list, node_editor, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GridSingleLine`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GridSingleLineProps {
    /// The buses.
    #[prop(default)]
    pub buses: Prop<Vec<SharedString>>,
    /// Each bus's voltage.
    #[prop(default)]
    pub voltages: Prop<Vec<SharedString>>,
    /// A board or a blueprint.
    #[prop(default)]
    pub variant: Prop<GridSingleLineVariant>,
}

/// The looks of [`GridSingleLine`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GridSingleLineVariant {
    /// A board.
    #[default]
    Board,
    /// A blueprint.
    Blueprint,
}

/// What a [`GridSingleLine`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GridSingleLineEvent {
    /// A link was drawn between two buses.
    #[args(from, to)]
    Link(u32, u32),
}

/// the single-line diagram: the buses patched on a board, a link drawn between two of them, and each bus with its voltage.
#[component]
pub fn GridSingleLine(props: GridSingleLineProps, cx: Scope<GridSingleLineEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    node_editor().label(copy::GL_TITLE()).nodes(props.buses).ports(split(copy::GL_PORTS())).labels(split(copy::GL_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { GridSingleLineVariant::Board => NodeEditorVariant::Board, GridSingleLineVariant::Blueprint => NodeEditorVariant::Blueprint }))
                        .on_connect(move |e: &NodeEditorEvent| if let NodeEditorEvent::Connect(a, _, b, _) = e { cx.emit(GridSingleLineEvent::Link(*a, *b)) })
                )
                .child(
                    description_list().title(copy::GL_BUSES()).terms(props.buses).details(props.voltages).variant(DescriptionListVariant::Rows)
                )
        })
    })
}
