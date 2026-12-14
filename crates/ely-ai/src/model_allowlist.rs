//! 2632 ModelAllowlist: which models may be used: how many are allowed of all, each model to allow with its provider, and a key to save. (compose 56501100)

use ely_nsh_base::{BadgeVariant, ButtonVariant, CheckboxGroupVariant, Size, StackVariant, badge, button, checkbox_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ModelAllowlist`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ModelAllowlistProps {
    /// Each model.
    #[prop(default)]
    pub models: Prop<Vec<SharedString>>,
    /// Each model's provider.
    #[prop(default)]
    pub providers: Prop<Vec<SharedString>>,
    /// The models allowed.
    #[prop(default)]
    pub allowed: Prop<Vec<SharedString>>,
    /// Cards or a list.
    #[prop(default)]
    pub variant: Prop<ModelAllowlistVariant>,
}

/// The looks of [`ModelAllowlist`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ModelAllowlistVariant {
    /// Cards.
    #[default]
    Card,
    /// A list.
    List,
}

/// What a [`ModelAllowlist`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ModelAllowlistEvent {
    /// The allowlist was saved.
    #[args(models)]
    Save(Vec<String>),
}

/// which models may be used: how many are allowed of all, each model to allow with its provider, and a key to save.
#[component]
pub fn ModelAllowlist(props: ModelAllowlistProps, cx: Scope<ModelAllowlistEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let picked = signal(props.allowed.get_untracked().iter().map(|s| s.to_string()).collect::<Vec<String>>());
            effect(move || picked.set(props.allowed.get().iter().map(|s| s.to_string()).collect::<Vec<String>>()));
            stack().variant(StackVariant::Column)
                .child(
                    badge().variant(BadgeVariant::Outline)
                        .label(Prop::bind(move || SharedString::from(copy::MA_COUNT().replace("{n}", &picked.with(|p| p.len()).to_string()).replace("{total}", &props.models.with(|m| m.len()).to_string()))))
                )
                .child(
                    checkbox_group().label(copy::MA_TITLE()).items(props.models).meta(props.providers).on_change(move |v: &Vec<String>| picked.set(v.clone()))
                        .value(Prop::bind(move || picked.with(|p| p.iter().map(|s| SharedString::from(s.clone())).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { ModelAllowlistVariant::Card => CheckboxGroupVariant::Card, ModelAllowlistVariant::List => CheckboxGroupVariant::List }))
                )
                .child(
                    button().label(copy::MA_SAVE()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(ModelAllowlistEvent::Save(picked.get_untracked())))
                )
        })
    })
}
