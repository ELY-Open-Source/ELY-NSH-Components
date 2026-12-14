//! 1192 SecretsManager: the secrets a pipeline can read: their names with when each changed, fields to add or replace one with a hidden value, and a confirm to delete the chosen one. (compose 849b3d11)

use ely_nsh_base::{ButtonVariant, InlineConfirmVariant, ListVariant, Size, StackVariant, button, inline_confirm, list, password_field, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SecretsManager`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SecretsManagerProps {
    /// The secret names.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// When each changed.
    #[prop(default)]
    pub updated: Prop<Vec<SharedString>>,
    /// Rows or an index.
    #[prop(default)]
    pub variant: Prop<SecretsManagerVariant>,
}

/// The looks of [`SecretsManager`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SecretsManagerVariant {
    /// Rows.
    #[default]
    Rows,
    /// An index.
    Index,
}

/// What a [`SecretsManager`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SecretsManagerEvent {
    /// A secret was saved.
    #[args(name, value)]
    Save(String, String),
    /// A secret was deleted.
    #[args(secret)]
    Delete(u32),
}

/// the secrets a pipeline can read: their names with when each changed, fields to add or replace one with a hidden value, and a confirm to delete the chosen one.
#[component]
pub fn SecretsManager(props: SecretsManagerProps, cx: Scope<SecretsManagerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            let name = signal(String::new());
            let value = signal(String::new());
            stack().variant(StackVariant::Column)
                .child(
                    list().label(copy::SM_LABEL()).items(props.names).empty(copy::SM_NONE()).size(Size::Small)
                        .descriptions(Prop::bind(move || props.updated.with(|u| u.iter().map(|x| SharedString::from(copy::SM_UPDATED().replace("{time}", x))).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { SecretsManagerVariant::Rows => ListVariant::Rows, SecretsManagerVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| at.set(*i))
                )
                .child(
                    inline_confirm().prompt(copy::SM_ASK()).confirm(copy::SM_YES()).cancel(copy::SM_NO()).done(copy::SM_DONE()).variant(InlineConfirmVariant::Danger).size(Size::Small)
                        .action(Prop::bind(move || SharedString::from(copy::SM_DELETE().replace("{name}", &props.names.with(|n| n.get(at.get() as usize).cloned().unwrap_or_default())))))
                        .on_confirm(move || cx.emit(SecretsManagerEvent::Delete(at.get())))
                )
                .child(
                    text_field().label(copy::SM_NAME()).placeholder(copy::SM_NAME_HINT()).size(Size::Small).on_change(move |v: &String| name.set(v.clone()))
                )
                .child(
                    password_field().label(copy::SM_VALUE()).hint(copy::SM_VALUE_HINT()).reveal(copy::SM_REVEAL()).size(Size::Small).on_change(move |v: &String| value.set(v.clone()))
                )
                .child(
                    button().label(copy::SM_SAVE()).variant(ButtonVariant::Primary).size(Size::Small).disabled(Prop::bind(move || name.with(|n| n.trim().is_empty()) || value.with(|v| v.is_empty())))
                        .on_press(move || cx.emit(SecretsManagerEvent::Save(name.get(), value.get())))
                )
        })
    })
}
