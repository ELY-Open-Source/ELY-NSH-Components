//! 2613 NodeLogDrawer: a node's log in a drawer: the node's name, its log lines filtered by level, and a key to copy them. (compose 56501100)

use ely_nsh_base::{CopyButtonVariant, DrawerVariant, LogViewerVariant, Size, copy_button, drawer, log_viewer};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NodeLogDrawer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NodeLogDrawerProps {
    /// Shown.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The node.
    #[prop(default)]
    pub node: Prop<SharedString>,
    /// The log lines, each LEVEL: text.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// Right, left or bottom.
    #[prop(default)]
    pub variant: Prop<NodeLogDrawerVariant>,
}

/// The looks of [`NodeLogDrawer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NodeLogDrawerVariant {
    /// From the bottom.
    #[default]
    Bottom,
    /// From the right.
    Right,
    /// From the left.
    Left,
}

/// What a [`NodeLogDrawer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NodeLogDrawerEvent {
    /// The drawer was closed.
    Close,
}

/// a node's log in a drawer: the node's name, its log lines filtered by level, and a key to copy them.
#[component]
pub fn NodeLogDrawer(props: NodeLogDrawerProps, cx: Scope<NodeLogDrawerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            drawer().open(props.open).title(props.node).close(copy::ND_CLOSE()).grabber(copy::ND_GRAB())
                .variant(Prop::bind(move || match props.variant.get() { NodeLogDrawerVariant::Bottom => DrawerVariant::Bottom, NodeLogDrawerVariant::Right => DrawerVariant::Right, NodeLogDrawerVariant::Left => DrawerVariant::Left }))
                .on_close(move || cx.emit(NodeLogDrawerEvent::Close))
                .child(
                    log_viewer().label(copy::ND_LOG()).lines(props.lines).placeholder(copy::ND_FILTER()).levels(split(copy::ND_LEVELS())).follow(copy::ND_FOLLOW()).paused(copy::ND_PAUSED()).variant(LogViewerVariant::Console)
                )
                .child(
                    copy_button().label(copy::ND_COPY()).variant(CopyButtonVariant::Outline).size(Size::Small).value(Prop::bind(move || SharedString::from(props.lines.with(|l| l.join("\n")))))
                )
        })
    })
}
