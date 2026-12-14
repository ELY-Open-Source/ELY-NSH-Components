//! 2431 LanguageSwitcher: choosing the language: a field to find one, and the languages by their own names with the name in the current language under each. (compose 13cd6e1b)

use ely_nsh_base::{RadioGroupVariant, Size, StackVariant, TextVariant, radio_group, search_field, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LanguageSwitcher`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LanguageSwitcherProps {
    /// Each language in its own words.
    #[prop(default)]
    pub natives: Prop<Vec<SharedString>>,
    /// Each language in the current one.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// The language in use.
    #[prop(default)]
    pub value: Prop<u32>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<LanguageSwitcherVariant>,
}

/// The looks of [`LanguageSwitcher`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LanguageSwitcherVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`LanguageSwitcher`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LanguageSwitcherEvent {
    /// A language was chosen.
    #[args(language)]
    Change(u32),
}

/// choosing the language: a field to find one, and the languages by their own names with the name in the current language under each.
#[component]
pub fn LanguageSwitcher(props: LanguageSwitcherProps, cx: Scope<LanguageSwitcherEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(SharedString::default());
            let shown = move || { let q = query.get().to_lowercase(); props.natives.with(|n| props.names.with(|m| (0..n.len()).filter(|i| n[*i].to_lowercase().contains(&q) || m.get(*i).is_some_and(|x| x.to_lowercase().contains(&q))).collect::<Vec<_>>())) };
            let pick = |v: &Vec<SharedString>, ix: Vec<usize>| ix.into_iter().map(|i| v.get(i).cloned().unwrap_or_default()).collect::<Vec<_>>();
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::LS_FIND()).value(Prop::bind(move || query.get())).placeholder(copy::LS_FIND_HINT()).clear(copy::LS_CLEAR()).size(Size::Small)
                        .on_change(move |v: &String| query.set(SharedString::from(v.clone())))
                )
                .child(
                    radio_group().label(copy::LS_TITLE()).items(Prop::bind(move || props.natives.with(|n| pick(n, shown())))).hints(Prop::bind(move || props.names.with(|n| pick(n, shown()))))
                        .value(Prop::bind(move || shown().iter().position(|i| *i as u32 == props.value.get()).unwrap_or(usize::MAX) as u32))
                        .variant(Prop::bind(move || match props.variant.get() { LanguageSwitcherVariant::List => RadioGroupVariant::List, LanguageSwitcherVariant::Card => RadioGroupVariant::Card }))
                        .on_change(move |i: &u32| if let Some(n) = shown().get(*i as usize) { cx.emit(LanguageSwitcherEvent::Change(*n as u32)) })
                )
                .child(
                    text().text(copy::LS_NOTE()).variant(TextVariant::Muted)
                )
        })
    })
}
