//! 1579 ConditionBuilder: the conditions that must hold before an automation runs, as rules joined by all or any, read back below. (compose 7fde77d6)

use ely_nsh_base::{PanelVariant, panel, query_builder};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ConditionBuilder`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ConditionBuilderProps {
    /// What a rule can test.
    #[prop(default)]
    pub fields: Prop<Vec<SharedString>>,
    /// A ruled or inset panel.
    #[prop(default)]
    pub variant: Prop<ConditionBuilderVariant>,
}

/// The looks of [`ConditionBuilder`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ConditionBuilderVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An inset panel.
    Inset,
}

/// What a [`ConditionBuilder`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ConditionBuilderEvent {
    /// A rule or the join changed: the conditions as read back.
    #[args(query)]
    Change(String),
}

/// the conditions that must hold before an automation runs, as rules joined by all or any, read back below.
#[component]
pub fn ConditionBuilder(props: ConditionBuilderProps, cx: Scope<ConditionBuilderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::CB_TITLE()).meta(copy::CB_META())
                .variant(Prop::bind(move || match props.variant.get() { ConditionBuilderVariant::Ruled => PanelVariant::Ruled, ConditionBuilderVariant::Inset => PanelVariant::Inset }))
                .child(
                    query_builder().title(copy::CB_RULES()).fields(props.fields).operators(split(copy::CB_OPERATORS())).placeholder(copy::CB_PLACEHOLDER()).combinators(split(copy::CB_JOINS())).add(copy::CB_ADD()).remove(copy::CB_REMOVE()).preview(copy::CB_PREVIEW())
                        .on_change(move |q: &String| cx.emit(ConditionBuilderEvent::Change(q.clone())))
                )
        })
    })
}
