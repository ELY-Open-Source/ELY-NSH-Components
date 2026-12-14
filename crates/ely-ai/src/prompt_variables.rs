//! 2578 PromptVariables: filling a prompt template: the variables as key and value rows, and the prompt as it reads with them filled in. (compose 56501100)

use ely_nsh_base::{CaptionVariant, KeyValueEditorVariant, StackVariant, caption, key_value_editor, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PromptVariables`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PromptVariablesProps {
    /// The template, with {{name}} where a variable goes.
    #[prop(default)]
    pub template: Prop<SharedString>,
    /// The variables as KEY=VALUE.
    #[prop(default)]
    pub pairs: Prop<Vec<SharedString>>,
    /// A table or ink.
    #[prop(default)]
    pub variant: Prop<PromptVariablesVariant>,
}

/// The looks of [`PromptVariables`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PromptVariablesVariant {
    /// A table.
    #[default]
    Table,
    /// Ink.
    Ink,
}

/// What a [`PromptVariables`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PromptVariablesEvent {
    /// The variables changed.
    #[args(pairs)]
    Change(Vec<String>),
}

/// filling a prompt template: the variables as key and value rows, and the prompt as it reads with them filled in.
#[component]
pub fn PromptVariables(props: PromptVariablesProps, cx: Scope<PromptVariablesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let pairs = signal(props.pairs.get_untracked().iter().map(|p| p.to_string()).collect::<Vec<String>>());
            effect(move || pairs.set(props.pairs.get().iter().map(|p| p.to_string()).collect::<Vec<String>>()));
            let filled = move || pairs.with(|ps| ps.iter().fold(props.template.get().to_string(), |t, p| match p.split_once('=') { Some((k, v)) => t.replace(&format!("{{{{{k}}}}}"), v), None => t }));
            stack().variant(StackVariant::Column)
                .child(
                    key_value_editor().title(copy::PV_TITLE()).key_label(copy::PV_KEY()).value_label(copy::PV_VALUE()).pairs(props.pairs).add(copy::PV_ADD()).remove(copy::PV_REMOVE()).duplicate(copy::PV_DUPLICATE())
                        .variant(Prop::bind(move || match props.variant.get() { PromptVariablesVariant::Table => KeyValueEditorVariant::Table, PromptVariablesVariant::Ink => KeyValueEditorVariant::Ink }))
                        .on_change(move |v: &Vec<String>| { pairs.set(v.clone()); cx.emit(PromptVariablesEvent::Change(v.clone())) })
                )
                .child(
                    caption().index(copy::PV_PREVIEW()).text(Prop::bind(move || SharedString::from(filled()))).variant(CaptionVariant::Figure)
                )
        })
    })
}
