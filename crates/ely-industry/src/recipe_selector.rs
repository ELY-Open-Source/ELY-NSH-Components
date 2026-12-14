//! 2203 RecipeSelector: recipes to load: each recipe with its version, the chosen recipe's parameters, and a key to load it to the line. (compose 0b56c0d9)

use ely_nsh_base::{ButtonVariant, ListVariant, StackVariant, button, description_list, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RecipeSelector`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RecipeSelectorProps {
    /// Each recipe.
    #[prop(default)]
    pub recipes: Prop<Vec<SharedString>>,
    /// Each recipe's version.
    #[prop(default)]
    pub versions: Prop<Vec<SharedString>>,
    /// The parameter names.
    #[prop(default)]
    pub terms: Prop<Vec<SharedString>>,
    /// Each recipe's parameter values.
    #[prop(default)]
    pub values: Prop<Vec<Vec<SharedString>>>,
    /// Rows or an index.
    #[prop(default)]
    pub variant: Prop<RecipeSelectorVariant>,
}

/// The looks of [`RecipeSelector`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RecipeSelectorVariant {
    /// Rows.
    #[default]
    Rows,
    /// An index.
    Index,
}

/// What a [`RecipeSelector`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RecipeSelectorEvent {
    /// A recipe was loaded.
    #[args(recipe)]
    Load(u32),
}

/// recipes to load: each recipe with its version, the chosen recipe's parameters, and a key to load it to the line.
#[component]
pub fn RecipeSelector(props: RecipeSelectorProps, cx: Scope<RecipeSelectorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(u32::MAX);
            stack().variant(StackVariant::Column)
                .child(
                    list().label(copy::RS_RECIPES()).items(props.recipes).descriptions(props.versions).empty(copy::RS_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { RecipeSelectorVariant::Rows => ListVariant::Rows, RecipeSelectorVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| at.set(*i))
                )
                .child(
                    description_list().title(copy::RS_PARAMETERS()).terms(props.terms).details(Prop::bind(move || props.values.with(|v| v.get(at.get() as usize).cloned().unwrap_or_default())))
                )
                .child(
                    button().label(copy::RS_LOAD()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || at.get() == u32::MAX)).on_press(move || cx.emit(RecipeSelectorEvent::Load(at.get_untracked())))
                )
        })
    })
}
