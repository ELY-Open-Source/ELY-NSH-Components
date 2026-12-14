//! 1264 VariablesInspector: the variables in the paused frame: the frame's name, and the locals and globals as sections of name and value, each value editable in place. (compose 849b3d11)

use ely_nsh_base::{InspectorEvent, InspectorVariant, StackVariant, TextVariant, inspector, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VariablesInspector`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VariablesInspectorProps {
    /// The frame paused in.
    #[prop(default)]
    pub frame: Prop<SharedString>,
    /// The scopes, as locals and globals.
    #[prop(default)]
    pub sections: Prop<Vec<SharedString>>,
    /// How many variables each scope holds.
    #[prop(default)]
    pub counts: Prop<Vec<u32>>,
    /// The variables' names.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// The variables' values.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// Panel or flush.
    #[prop(default)]
    pub variant: Prop<VariablesInspectorVariant>,
}

/// The looks of [`VariablesInspector`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VariablesInspectorVariant {
    /// A panel.
    #[default]
    Panel,
    /// Flush.
    Flush,
}

/// What a [`VariablesInspector`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VariablesInspectorEvent {
    /// A variable's value was set.
    #[args(variable, value)]
    Change(u32, String),
}

/// the variables in the paused frame: the frame's name, and the locals and globals as sections of name and value, each value editable in place.
#[component]
pub fn VariablesInspector(props: VariablesInspectorProps, cx: Scope<VariablesInspectorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::VI_FRAME().replace("{frame}", &props.frame.get()))))
                )
                .child(
                    inspector().label(copy::VI_LABEL()).sections(props.sections).counts(props.counts).fields(props.names).values(props.values).empty(copy::VI_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { VariablesInspectorVariant::Panel => InspectorVariant::Panel, VariablesInspectorVariant::Flush => InspectorVariant::Flush }))
                        .on_change(move |e: &InspectorEvent| { let InspectorEvent::Change(i, v) = e; cx.emit(VariablesInspectorEvent::Change(*i, v.to_string())) })
                )
        })
    })
}
