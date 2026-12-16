//! 2618 EnvironmentVars: a workflow's environment variables: the environment to edit, its variables as key and value rows, and a key to save them. (compose 20975926)

use ely_nsh_base::{ButtonVariant, KeyValueEditorVariant, Size, StackVariant, button, key_value_editor, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EnvironmentVars`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EnvironmentVarsProps {
    /// The variables as KEY=VALUE.
    #[prop(default)]
    pub pairs: Prop<Vec<SharedString>>,
    /// Development, staging or production.
    #[prop(default)]
    pub environment: Prop<u32>,
    /// A table or ink.
    #[prop(default)]
    pub variant: Prop<EnvironmentVarsVariant>,
}

/// The looks of [`EnvironmentVars`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EnvironmentVarsVariant {
    /// A table.
    #[default]
    Table,
    /// Ink.
    Ink,
}

/// What a [`EnvironmentVars`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EnvironmentVarsEvent {
    /// An environment was picked.
    #[args(environment)]
    Environment(u32),
    /// The variables were saved.
    #[args(pairs)]
    Save(Vec<String>),
}

/// a workflow's environment variables: the environment to edit, its variables as key and value rows, and a key to save them.
#[component]
pub fn EnvironmentVars(props: EnvironmentVarsProps, cx: Scope<EnvironmentVarsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let pairs = signal(props.pairs.get_untracked().iter().map(|p| p.to_string()).collect::<Vec<String>>());
            effect(move || pairs.set(props.pairs.get().iter().map(|p| p.to_string()).collect::<Vec<String>>()));
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::EN_ENV()).items(split(copy::EN_ENVS())).value(props.environment).size(Size::Small).on_change(move |i: &u32| cx.emit(EnvironmentVarsEvent::Environment(*i)))
                )
                .child(
                    key_value_editor().title(copy::EN_TITLE()).key_label(copy::EN_KEY()).value_label(copy::EN_VALUE()).pairs(props.pairs).add(copy::EN_ADD()).remove(copy::EN_REMOVE()).duplicate(copy::EN_DUPLICATE())
                        .variant(Prop::bind(move || match props.variant.get() { EnvironmentVarsVariant::Table => KeyValueEditorVariant::Table, EnvironmentVarsVariant::Ink => KeyValueEditorVariant::Ink }))
                        .on_change(move |v: &Vec<String>| pairs.set(v.clone()))
                )
                .child(
                    button().label(copy::EN_SAVE()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(EnvironmentVarsEvent::Save(pairs.get_untracked())))
                )
        })
    })
}
