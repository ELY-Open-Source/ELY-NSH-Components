//! 0824 AllergyList: what a patient reacts to: each allergen with its reaction and a severity word, a warning while any is severe, and a key to add one. (compose 3d84b62d)

use ely_nsh_base::{ButtonVariant, CalloutVariant, ListVariant, StackVariant, button, callout, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AllergyList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AllergyListProps {
    /// The allergens.
    #[prop(default)]
    pub allergens: Prop<Vec<SharedString>>,
    /// Each one's reaction.
    #[prop(default)]
    pub reactions: Prop<Vec<SharedString>>,
    /// Each one's severity: 0 mild, 1 moderate, 2 severe.
    #[prop(default)]
    pub severities: Prop<Vec<u32>>,
    /// Rows or index.
    #[prop(default)]
    pub variant: Prop<AllergyListVariant>,
}

/// The looks of [`AllergyList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AllergyListVariant {
    /// Rows.
    #[default]
    Rows,
    /// An index.
    Index,
}

/// What a [`AllergyList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AllergyListEvent {
    /// Adding an allergy was asked for.
    Add,
    /// An allergy was opened.
    #[args(allergy)]
    Open(u32),
}

/// what a patient reacts to: each allergen with its reaction and a severity word, a warning while any is severe, and a key to add one.
#[component]
pub fn AllergyList(props: AllergyListProps, cx: Scope<AllergyListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let severe = move || props.severities.with(|s| s.iter().any(|x| *x >= 2));
            let notes = move || { let words = split(copy::AL_LEVELS()); props.reactions.with(|r| props.severities.with(|s| r.iter().enumerate().map(|(i, x)| SharedString::from(format!("{} · {}", words[s.get(i).copied().unwrap_or(0).min(2) as usize], x))).collect::<Vec<_>>())) };
            let warn = dynamic(move || if severe() { callout().title(copy::AL_SEVERE()).body(copy::AL_SEVERE_BODY()).variant(CalloutVariant::Warning).into_element() } else { stack().into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    warn
                )
                .child(
                    list().label(copy::AL_LABEL()).items(props.allergens).descriptions(Prop::bind(notes)).empty(copy::AL_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { AllergyListVariant::Rows => ListVariant::Rows, AllergyListVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| cx.emit(AllergyListEvent::Open(*i)))
                )
                .child(
                    button().label(copy::AL_ADD()).variant(ButtonVariant::Outline).on_press(move || cx.emit(AllergyListEvent::Add))
                )
        })
    })
}
