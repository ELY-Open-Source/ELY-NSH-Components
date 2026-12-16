//! 2547 ToolCallCard: one tool call: the tool and how long it took, a tag for running, done or failed, the arguments as a tree, and a key to run it again. (compose 20975926)

use ely_nsh_base::{BadgeVariant, CardVariant, JsonViewerVariant, Size, badge, card, json_viewer};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ToolCallCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ToolCallCardProps {
    /// The tool called.
    #[prop(default)]
    pub tool: Prop<SharedString>,
    /// The arguments as JSON.
    #[prop(default)]
    pub args: Prop<SharedString>,
    /// 0 running, 1 done, 2 failed.
    #[prop(default)]
    pub state: Prop<u32>,
    /// How long it took.
    #[prop(default)]
    pub duration: Prop<SharedString>,
    /// A tree or text.
    #[prop(default)]
    pub variant: Prop<ToolCallCardVariant>,
}

/// The looks of [`ToolCallCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ToolCallCardVariant {
    /// A tree.
    #[default]
    Tree,
    /// Text.
    Text,
}

/// What a [`ToolCallCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToolCallCardEvent {
    /// Run again was pressed.
    Rerun,
}

/// one tool call: the tool and how long it took, a tag for running, done or failed, the arguments as a tree, and a key to run it again.
#[component]
pub fn ToolCallCard(props: ToolCallCardProps, cx: Scope<ToolCallCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(props.tool).meta(props.duration).action(copy::TC_RERUN()).variant(CardVariant::Outline).on_action(move || cx.emit(ToolCallCardEvent::Rerun))
                .child(
                    badge().size(Size::Small)
                        .label(Prop::bind(move || split(copy::TC_STATES()).get(props.state.get() as usize).cloned().unwrap_or_default()))
                        .variant(Prop::bind(move || match props.state.get() { 0 => BadgeVariant::Live, 1 => BadgeVariant::Ink, _ => BadgeVariant::Accent }))
                )
                .child(
                    json_viewer().label(copy::TC_ARGS()).source(props.args).expand(copy::TC_EXPAND()).collapse(copy::TC_COLLAPSE()).copy(copy::TC_COPY()).copied(copy::TC_COPIED())
                        .variant(Prop::bind(move || match props.variant.get() { ToolCallCardVariant::Tree => JsonViewerVariant::Tree, ToolCallCardVariant::Text => JsonViewerVariant::Text }))
                )
        })
    })
}
