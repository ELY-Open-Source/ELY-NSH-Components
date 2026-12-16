//! 2605 LlmNode: an LLM step on the board: its name and model, the prompt it sends, its tokens in and out and its time on the last run, and a key to edit it. (compose 20975926)

use ely_nsh_base::{ButtonVariant, CodeVariant, KpiStripVariant, PanelVariant, Size, button, code, kpi_strip, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LlmNode`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LlmNodeProps {
    /// The step's name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The model it calls.
    #[prop(default)]
    pub model: Prop<SharedString>,
    /// The prompt it sends.
    #[prop(default)]
    pub prompt: Prop<SharedString>,
    /// Tokens in, tokens out and time.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// Ruled, ink or inset.
    #[prop(default)]
    pub variant: Prop<LlmNodeVariant>,
}

/// The looks of [`LlmNode`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LlmNodeVariant {
    /// Ruled.
    #[default]
    Ruled,
    /// Ink.
    Ink,
    /// Inset.
    Inset,
}

/// What a [`LlmNode`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LlmNodeEvent {
    /// Edit was pressed.
    Edit,
}

/// an LLM step on the board: its name and model, the prompt it sends, its tokens in and out and its time on the last run, and a key to edit it.
#[component]
pub fn LlmNode(props: LlmNodeProps, cx: Scope<LlmNodeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(props.name).meta(props.model)
                .variant(Prop::bind(move || match props.variant.get() { LlmNodeVariant::Ruled => PanelVariant::Ruled, LlmNodeVariant::Ink => PanelVariant::Ink, LlmNodeVariant::Inset => PanelVariant::Inset }))
                .child(
                    code().text(props.prompt).variant(CodeVariant::Muted)
                )
                .child(
                    kpi_strip().label(copy::LN_LAST()).items(split(copy::LN_TERMS())).values(props.figures).variant(KpiStripVariant::Strip)
                )
                .child(
                    button().label(copy::LN_EDIT()).variant(ButtonVariant::Link).size(Size::Small).on_press(move || cx.emit(LlmNodeEvent::Edit))
                )
        })
    })
}
