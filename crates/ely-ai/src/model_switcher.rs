//! 2535 ModelSwitcher: the model picker: a menu of models, and for the one picked its context window, speed and price. (compose 56501100)

use ely_nsh_base::{DescriptionListVariant, DropdownMenuVariant, StackVariant, description_list, dropdown_menu, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ModelSwitcher`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ModelSwitcherProps {
    /// Each model.
    #[prop(default)]
    pub models: Prop<Vec<SharedString>>,
    /// Each model's context window.
    #[prop(default)]
    pub contexts: Prop<Vec<SharedString>>,
    /// Each model's speed.
    #[prop(default)]
    pub speeds: Prop<Vec<SharedString>>,
    /// Each model's price.
    #[prop(default)]
    pub prices: Prop<Vec<SharedString>>,
    /// The model picked.
    #[prop(default)]
    pub value: Prop<u32>,
    /// A field or quiet.
    #[prop(default)]
    pub variant: Prop<ModelSwitcherVariant>,
}

/// The looks of [`ModelSwitcher`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ModelSwitcherVariant {
    /// A field.
    #[default]
    Field,
    /// Quiet.
    Quiet,
}

/// What a [`ModelSwitcher`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ModelSwitcherEvent {
    /// A model was picked.
    #[args(model)]
    Change(u32),
}

/// the model picker: a menu of models, and for the one picked its context window, speed and price.
#[component]
pub fn ModelSwitcher(props: ModelSwitcherProps, cx: Scope<ModelSwitcherEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = move |v: Prop<Vec<SharedString>>| v.with(|l| l.get(props.value.get() as usize).cloned().unwrap_or_default());
            stack().variant(StackVariant::Column)
                .child(
                    dropdown_menu().label(copy::MS_LABEL()).trigger(Prop::bind(move || at(props.models))).items(props.models).value(props.value).checked(copy::MS_CHECKED())
                        .variant(Prop::bind(move || match props.variant.get() { ModelSwitcherVariant::Field => DropdownMenuVariant::Field, ModelSwitcherVariant::Quiet => DropdownMenuVariant::Quiet }))
                        .on_change(move |i: &u32| cx.emit(ModelSwitcherEvent::Change(*i)))
                )
                .child(
                    description_list().title(copy::MS_SPECS()).terms(split(copy::MS_TERMS())).variant(DescriptionListVariant::Cells)
                        .details(Prop::bind(move || vec![at(props.contexts), at(props.speeds), at(props.prices)]))
                )
        })
    })
}
