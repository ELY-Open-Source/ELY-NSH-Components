//! 1612 DiagnosticsPanel: a device's diagnostics: keys to ping it or export a report, and the last report as folding JSON. (compose 7fde77d6)

use ely_nsh_base::{ButtonGroupVariant, JsonViewerVariant, Size, StackVariant, button_group, json_viewer, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DiagnosticsPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DiagnosticsPanelProps {
    /// The last report, as JSON.
    #[prop(default)]
    pub report: Prop<SharedString>,
    /// A tree or text view.
    #[prop(default)]
    pub variant: Prop<DiagnosticsPanelVariant>,
}

/// The looks of [`DiagnosticsPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DiagnosticsPanelVariant {
    /// A tree.
    #[default]
    Tree,
    /// Text.
    Text,
}

/// What a [`DiagnosticsPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DiagnosticsPanelEvent {
    /// A key was pressed: 0 ping, 1 run checks, 2 export.
    #[args(action)]
    Act(u32),
}

/// a device's diagnostics: keys to ping it or export a report, and the last report as folding JSON.
#[component]
pub fn DiagnosticsPanel(props: DiagnosticsPanelProps, cx: Scope<DiagnosticsPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    button_group().label(copy::DX_LABEL()).items(split(copy::DX_TOOLS())).variant(ButtonGroupVariant::Outline).size(Size::Small).on_press(move |i: &u32| cx.emit(DiagnosticsPanelEvent::Act(*i)))
                )
                .child(
                    json_viewer().label(copy::DX_REPORT()).source(props.report).expand(copy::DX_EXPAND()).collapse(copy::DX_COLLAPSE()).copy(copy::DX_COPY()).copied(copy::DX_COPIED())
                        .variant(Prop::bind(move || match props.variant.get() { DiagnosticsPanelVariant::Tree => JsonViewerVariant::Tree, DiagnosticsPanelVariant::Text => JsonViewerVariant::Text }))
                )
        })
    })
}
