//! 2566 ToolSchemaEditor: a tool's input schema: the JSON in an editor, the errors found in it each linked to its field, and a key to save it. (compose 20975926)

use ely_nsh_base::{ButtonVariant, CodeEditorVariant, Size, StackVariant, ValidationSummaryVariant, button, code_editor, stack, validation_summary};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ToolSchemaEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ToolSchemaEditorProps {
    /// The schema as JSON.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Each error.
    #[prop(default)]
    pub errors: Prop<Vec<SharedString>>,
    /// The field each error is on.
    #[prop(default)]
    pub fields: Prop<Vec<SharedString>>,
    /// A panel or bare.
    #[prop(default)]
    pub variant: Prop<ToolSchemaEditorVariant>,
}

/// The looks of [`ToolSchemaEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ToolSchemaEditorVariant {
    /// A panel.
    #[default]
    Panel,
    /// Bare.
    Bare,
}

/// What a [`ToolSchemaEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToolSchemaEditorEvent {
    /// The schema was edited.
    #[args(schema)]
    Change(String),
    /// Save was pressed.
    Save,
    /// An error was opened.
    #[args(error)]
    Jump(u32),
}

/// a tool's input schema: the JSON in an editor, the errors found in it each linked to its field, and a key to save it.
#[component]
pub fn ToolSchemaEditor(props: ToolSchemaEditorProps, cx: Scope<ToolSchemaEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    code_editor().label(copy::TS_TITLE()).value(props.value).filename(copy::TS_FILE()).labels(split(copy::TS_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ToolSchemaEditorVariant::Panel => CodeEditorVariant::Panel, ToolSchemaEditorVariant::Bare => CodeEditorVariant::Bare }))
                        .on_change(move |v: &String| cx.emit(ToolSchemaEditorEvent::Change(v.clone())))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            validation_summary().heading(copy::TS_ERRORS()).items(props.errors).fields(props.fields).label(copy::TS_CHECK()).jump(copy::TS_JUMP()).variant(ValidationSummaryVariant::Box)
                                .on_jump(move |i: &u32| cx.emit(ToolSchemaEditorEvent::Jump(*i)))
                        )
                        .child(
                            button().label(copy::TS_SAVE()).variant(ButtonVariant::Primary).size(Size::Small).disabled(Prop::bind(move || props.errors.with(|e| !e.is_empty())))
                                .on_press(move || cx.emit(ToolSchemaEditorEvent::Save))
                        )
                )
        })
    })
}
