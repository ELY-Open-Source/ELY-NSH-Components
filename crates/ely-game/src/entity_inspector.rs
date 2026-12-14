//! 2171 EntityInspector: the selected object's components in folding sections, transform, renderer, collider and script, each field edited in place. (compose d6285785)

use ely_nsh_base::{InspectorEvent, InspectorVariant, StackVariant, inspector, label, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EntityInspector`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EntityInspectorProps {
    /// The selected object.
    #[prop(default)]
    pub entity: Prop<SharedString>,
    /// How many fields each section holds.
    #[prop(default)]
    pub counts: Prop<Vec<u32>>,
    /// The field names.
    #[prop(default)]
    pub fields: Prop<Vec<SharedString>>,
    /// The field values.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// A panel or flush.
    #[prop(default)]
    pub variant: Prop<EntityInspectorVariant>,
}

/// The looks of [`EntityInspector`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EntityInspectorVariant {
    /// A panel.
    #[default]
    Panel,
    /// Flush.
    Flush,
}

/// What a [`EntityInspector`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EntityInspectorEvent {
    /// A field changed.
    #[args(field, value)]
    Change(u32, String),
}

/// the selected object's components in folding sections, transform, renderer, collider and script, each field edited in place.
#[component]
pub fn EntityInspector(props: EntityInspectorProps, cx: Scope<EntityInspectorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    label().text(props.entity).note(copy::EI_SELECTED())
                )
                .child(
                    inspector().label(copy::EI_TITLE()).sections(split(copy::EI_SECTIONS())).counts(props.counts).fields(props.fields).values(props.values).empty(copy::EI_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { EntityInspectorVariant::Panel => InspectorVariant::Panel, EntityInspectorVariant::Flush => InspectorVariant::Flush }))
                        .on_change(move |e: &InspectorEvent| { let InspectorEvent::Change(i, v) = e; cx.emit(EntityInspectorEvent::Change(*i, v.to_string())) })
                )
        })
    })
}
