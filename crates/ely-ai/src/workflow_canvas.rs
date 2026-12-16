//! 2603 WorkflowCanvas: the workflow board: a key to run it, the nodes patched into a chain to wire and rearrange, and a status line with the node count and the last run. (compose 20975926)

use ely_nsh_base::{LoadingButtonVariant, NodeEditorEvent, NodeEditorVariant, Size, StackVariant, StatusBarVariant, loading_button, node_editor, stack, status_bar};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WorkflowCanvas`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WorkflowCanvasProps {
    /// The node kinds on the board.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// The node count, the last run and its result.
    #[prop(default)]
    pub status: Prop<Vec<SharedString>>,
    /// A run is in progress.
    #[prop(default)]
    pub running: Prop<bool>,
    /// A board or a blueprint.
    #[prop(default)]
    pub variant: Prop<WorkflowCanvasVariant>,
}

/// The looks of [`WorkflowCanvas`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WorkflowCanvasVariant {
    /// A board.
    #[default]
    Board,
    /// A blueprint.
    Blueprint,
}

/// What a [`WorkflowCanvas`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WorkflowCanvasEvent {
    /// Run was pressed.
    Run,
    /// Two nodes were wired.
    #[args(from, to)]
    Connect(u32, u32),
}

/// the workflow board: a key to run it, the nodes patched into a chain to wire and rearrange, and a status line with the node count and the last run.
#[component]
pub fn WorkflowCanvas(props: WorkflowCanvasProps, cx: Scope<WorkflowCanvasEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    loading_button().label(copy::WC_RUN()).loading(props.running).variant(LoadingButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(WorkflowCanvasEvent::Run))
                )
                .child(
                    node_editor().label(copy::WC_BOARD()).nodes(props.kinds).ports(split(copy::WC_PORTS())).labels(split(copy::WC_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { WorkflowCanvasVariant::Board => NodeEditorVariant::Board, WorkflowCanvasVariant::Blueprint => NodeEditorVariant::Blueprint }))
                        .on_connect(move |e: &NodeEditorEvent| if let NodeEditorEvent::Connect(a, _, b, _) = e { cx.emit(WorkflowCanvasEvent::Connect(*a, *b)) })
                )
                .child(
                    status_bar().label(copy::WC_STATUS()).items(split(copy::WC_TERMS())).values(props.status).variant(StatusBarVariant::Ink)
                )
        })
    })
}
