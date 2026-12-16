//! 0485 AccountSwitcher: the current account on a key; the key opens a card listing every account with its balance to switch to. (compose e926d1c2)

use ely_nsh_base::{ListBoxVariant, PopoverVariant, SelectItem, list_box, popover};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AccountSwitcher`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AccountSwitcherProps {
    /// Each account's name.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each account's balance, as the caller writes it.
    #[prop(default)]
    pub balances: Prop<Vec<SharedString>>,
    /// The current account's index.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Card or ink popover.
    #[prop(default)]
    pub variant: Prop<AccountSwitcherVariant>,
}

/// The looks of [`AccountSwitcher`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AccountSwitcherVariant {
    /// A card popover.
    #[default]
    Card,
    /// An inverted popover.
    Ink,
}

/// What a [`AccountSwitcher`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AccountSwitcherEvent {
    /// Another account was chosen.
    #[args(index)]
    Change(u32),
}

/// the current account on a key; the key opens a card listing every account with its balance to switch to.
#[component]
pub fn AccountSwitcher(props: AccountSwitcherProps, cx: Scope<AccountSwitcherEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let current = signal(0u32);
            effect(move || current.set(props.value.get()));
            let items = move || props.names.with(|n| n.iter().enumerate().map(|(i, name)| SelectItem::new(i.to_string(), format!("{name} · {}", props.balances.with(|b| b.get(i).cloned().unwrap_or_default())))).collect::<Vec<_>>());
            popover().title(copy::AW_TITLE()).close(copy::AW_CLOSE())
                .trigger(Prop::bind(move || props.names.with(|n| n.get(current.get() as usize).cloned().unwrap_or_default())))
                .variant(Prop::bind(move || match props.variant.get() { AccountSwitcherVariant::Card => PopoverVariant::Card, AccountSwitcherVariant::Ink => PopoverVariant::Ink }))
                .child(
                    list_box().label(copy::AW_LIST()).items(Prop::bind(items)).value(Prop::bind(move || Some(SharedString::from(current.get().to_string())))).variant(ListBoxVariant::Quiet)
                        .on_change(move |v: &String| if let Ok(i) = v.parse::<u32>() { current.set(i); cx.emit(AccountSwitcherEvent::Change(i)) })
                )
        })
    })
}
