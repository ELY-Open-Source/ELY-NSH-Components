//! 2606 ToolNode: a tool step on the board: the tool, a dot for its last result, each parameter with the value fed to it, and a key to test it. (compose 20975926)

use ely_nsh_base::{ButtonVariant, DescriptionListVariant, PanelVariant, Size, StatusDotVariant, button, description_list, panel, status_dot};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ToolNode`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ToolNodeProps {
    /// The tool.
    #[prop(default)]
    pub tool: Prop<SharedString>,
    /// Each parameter.
    #[prop(default)]
    pub params: Prop<Vec<SharedString>>,
    /// The value fed to each.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// The last result: 0 none, 1 ok, 2 failed.
    #[prop(default)]
    pub state: Prop<u32>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<ToolNodeVariant>,
}

/// The looks of [`ToolNode`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ToolNodeVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// What a [`ToolNode`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToolNodeEvent {
    /// Test was pressed.
    Test,
}

/// a tool step on the board: the tool, a dot for its last result, each parameter with the value fed to it, and a key to test it.
#[component]
pub fn ToolNode(props: ToolNodeProps, cx: Scope<ToolNodeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(props.tool).meta(copy::TN_KIND()).variant(PanelVariant::Ruled)
                .child(
                    status_dot().size(Size::Small)
                        .label(Prop::bind(move || split(copy::TN_STATES()).get(props.state.get() as usize).cloned().unwrap_or_default()))
                        .variant(Prop::bind(move || match props.state.get() { 1 => StatusDotVariant::Online, 2 => StatusDotVariant::Offline, _ => StatusDotVariant::Idle }))
                )
                .child(
                    description_list().title(copy::TN_PARAMS()).terms(props.params).details(props.values)
                        .variant(Prop::bind(move || match props.variant.get() { ToolNodeVariant::Rows => DescriptionListVariant::Rows, ToolNodeVariant::Cells => DescriptionListVariant::Cells }))
                )
                .child(
                    button().label(copy::TN_TEST()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(ToolNodeEvent::Test))
                )
        })
    })
}
