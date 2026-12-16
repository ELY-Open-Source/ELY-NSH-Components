//! 1195 WorkflowYamlEditor: a workflow file in YAML: the editor, a summary of what is wrong with it (tabs for indent, no trigger, no jobs) with the line, and a key to save once it is clean. (compose 82517136)

use ely_nsh_base::{ButtonVariant, CodeEditorVariant, Size, StackVariant, ValidationSummaryVariant, button, code_editor, stack, validation_summary};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WorkflowYamlEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WorkflowYamlEditorProps {
    /// The workflow file's path.
    #[prop(default)]
    pub path: Prop<SharedString>,
    /// The YAML.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Panel or bare editor.
    #[prop(default)]
    pub variant: Prop<WorkflowYamlEditorVariant>,
}

/// The looks of [`WorkflowYamlEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WorkflowYamlEditorVariant {
    /// A panel.
    #[default]
    Panel,
    /// Bare.
    Bare,
}

/// What a [`WorkflowYamlEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WorkflowYamlEditorEvent {
    /// The file was saved: its text.
    #[args(text)]
    Save(String),
}

/// a workflow file in YAML: the editor, a summary of what is wrong with it (tabs for indent, no trigger, no jobs) with the line, and a key to save once it is clean.
#[component]
pub fn WorkflowYamlEditor(props: WorkflowYamlEditorProps, cx: Scope<WorkflowYamlEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let text = signal(props.value.get_untracked().to_string());
            effect(move || text.set(props.value.get().to_string()));
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let problems = move || text.with(|t| { let mut out = Vec::<(usize, u32)>::new();
                if let Some(n) = t.lines().position(|l| l.starts_with('\t') || l.trim_start_matches(' ').starts_with('\t')) { out.push((0, n as u32 + 1)) }
                if !t.lines().any(|l| l.starts_with("on:")) { out.push((1, 1)) }
                if !t.lines().any(|l| l.starts_with("jobs:")) { out.push((2, 1)) }
                out });
            stack().variant(StackVariant::Column)
                .child(
                    code_editor().label(copy::WY_LABEL()).filename(props.path).labels(split(copy::WY_EDITOR_WORDS())).value(props.value)
                        .variant(Prop::bind(move || match props.variant.get() { WorkflowYamlEditorVariant::Panel => CodeEditorVariant::Panel, WorkflowYamlEditorVariant::Bare => CodeEditorVariant::Bare }))
                        .on_change(move |v: &String| text.set(v.clone()))
                )
                .child(
                    validation_summary().heading(copy::WY_HEADING()).label(copy::WY_SUMMARY()).jump(copy::WY_JUMP()).variant(ValidationSummaryVariant::Box)
                        .items(Prop::bind(move || problems().into_iter().map(|(k, _)| SharedString::from(ely_nsh_base::copy::parts(copy::WY_ERRORS()).into_iter().nth(k).unwrap_or_default())).collect::<Vec<_>>()))
                        .fields(Prop::bind(move || problems().into_iter().map(|(_, n)| SharedString::from(copy::WY_LINE().replace("{n}", &n.to_string()))).collect::<Vec<_>>()))
                )
                .child(
                    button().label(copy::WY_SAVE()).variant(ButtonVariant::Primary).size(Size::Small).disabled(Prop::bind(move || !problems().is_empty()))
                        .on_press(move || cx.emit(WorkflowYamlEditorEvent::Save(text.get())))
                )
        })
    })
}
