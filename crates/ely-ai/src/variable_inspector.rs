//! 2611 VariableInspector: the variables of a run: a search, and the variables grouped as inputs, step outputs and globals, each with its value to edit. (compose 56501100)

use ely_nsh_base::{InspectorEvent, InspectorVariant, Size, StackVariant, inspector, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VariableInspector`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VariableInspectorProps {
    /// The groups.
    #[prop(default)]
    pub sections: Prop<Vec<SharedString>>,
    /// How many variables each group holds.
    #[prop(default)]
    pub counts: Prop<Vec<u32>>,
    /// The variables.
    #[prop(default)]
    pub fields: Prop<Vec<SharedString>>,
    /// Each variable's value.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// A panel or flush.
    #[prop(default)]
    pub variant: Prop<VariableInspectorVariant>,
}

/// The looks of [`VariableInspector`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VariableInspectorVariant {
    /// A panel.
    #[default]
    Panel,
    /// Flush.
    Flush,
}

/// What a [`VariableInspector`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VariableInspectorEvent {
    /// A value was edited.
    #[args(variable, value)]
    Change(u32, SharedString),
    /// A search was run.
    #[args(query)]
    Search(String),
}

/// the variables of a run: a search, and the variables grouped as inputs, step outputs and globals, each with its value to edit.
#[component]
pub fn VariableInspector(props: VariableInspectorProps, cx: Scope<VariableInspectorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::VI_SEARCH()).placeholder(copy::VI_HINT()).clear(copy::VI_CLEAR()).size(Size::Small).on_submit(move |q: &String| cx.emit(VariableInspectorEvent::Search(q.clone())))
                )
                .child(
                    inspector().label(copy::VI_TITLE()).sections(props.sections).counts(props.counts).fields(props.fields).values(props.values).empty(copy::VI_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { VariableInspectorVariant::Panel => InspectorVariant::Panel, VariableInspectorVariant::Flush => InspectorVariant::Flush }))
                        .on_change(move |e: &InspectorEvent| { let InspectorEvent::Change(i, v) = e; cx.emit(VariableInspectorEvent::Change(*i, v.clone())) })
                )
        })
    })
}
