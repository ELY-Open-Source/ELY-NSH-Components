//! 0476 AccountCardStack: the accounts as a deck of cards, the chosen one inked on top; the others open with their key or by the dots. (compose e926d1c2)

use ely_nsh_base::{CardVariant, StackVariant, card, page_dots, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AccountCardStack`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AccountCardStackProps {
    /// Each account's name.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each account's masked number.
    #[prop(default)]
    pub numbers: Prop<Vec<SharedString>>,
    /// Each account's balance, as the caller writes it.
    #[prop(default)]
    pub balances: Prop<Vec<SharedString>>,
    /// Stacked or side by side.
    #[prop(default)]
    pub variant: Prop<AccountCardStackVariant>,
}

/// The looks of [`AccountCardStack`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AccountCardStackVariant {
    /// Cards in a column.
    #[default]
    Deck,
    /// Cards in a row.
    Strip,
}

/// What a [`AccountCardStack`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AccountCardStackEvent {
    /// An account was brought to the top.
    #[args(index)]
    Select(u32),
}

/// the accounts as a deck of cards, the chosen one inked on top; the others open with their key or by the dots.
#[component]
pub fn AccountCardStack(props: AccountCardStackProps, cx: Scope<AccountCardStackEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let current = signal(0u32);
            let deck = dynamic(move || {
                let cards = props.names.get().into_iter().enumerate().map(|(i, name)| {
                    let top = i as u32 == current.get();
                    card().title(name).meta(props.numbers.with(|v| v.get(i).cloned().unwrap_or_default())).body(props.balances.with(|v| v.get(i).cloned().unwrap_or_default()))
                        .action(if top { SharedString::default() } else { copy::AS_OPEN() }).variant(if top { CardVariant::Ink } else { CardVariant::Outline })
                        .on_action(move || { current.set(i as u32); cx.emit(AccountCardStackEvent::Select(i as u32)) })
                });
                stack().variant(match props.variant.get() { AccountCardStackVariant::Deck => StackVariant::Column, AccountCardStackVariant::Strip => StackVariant::Row }).children(cards).into_element()
            });
            stack().variant(StackVariant::Column)
                .child(deck)
                .child(
                    page_dots().total(Prop::bind(move || props.names.with(Vec::len) as u32)).value(Prop::bind(move || current.get())).label(copy::AS_LABEL()).item_label(copy::AS_ITEM())
                        .on_change(move |i: &u32| { current.set(*i); cx.emit(AccountCardStackEvent::Select(*i)) })
                )
        })
    })
}
