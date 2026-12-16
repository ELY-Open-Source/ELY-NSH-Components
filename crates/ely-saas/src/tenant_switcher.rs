//! 1157 TenantSwitcher: moving between the organizations a user belongs to: the current one's mark, name and role, a pane of the others with a search, and a key to create a new one. (compose ffc44666)

use ely_nsh_base::{AvatarVariant, BadgeVariant, ButtonVariant, ListBoxVariant, PopoverVariant, SelectItem, Size, StackVariant, avatar, badge, button, list_box, popover, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TenantSwitcher`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TenantSwitcherProps {
    /// The organizations.
    #[prop(default)]
    pub tenants: Prop<Vec<SharedString>>,
    /// The user's role in each.
    #[prop(default)]
    pub roles: Prop<Vec<SharedString>>,
    /// The organization in use.
    #[prop(default)]
    pub current: Prop<u32>,
    /// A card or ink pane.
    #[prop(default)]
    pub variant: Prop<TenantSwitcherVariant>,
}

/// The looks of [`TenantSwitcher`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TenantSwitcherVariant {
    /// A card.
    #[default]
    Card,
    /// Ink.
    Ink,
}

/// What a [`TenantSwitcher`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TenantSwitcherEvent {
    /// Another organization was chosen.
    #[args(tenant)]
    Switch(u32),
    /// A new organization was asked for.
    Create,
}

/// moving between the organizations a user belongs to: the current one's mark, name and role, a pane of the others with a search, and a key to create a new one.
#[component]
pub fn TenantSwitcher(props: TenantSwitcherProps, cx: Scope<TenantSwitcherEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(String::new());
            let name = move || props.tenants.with(|t| t.get(props.current.get() as usize).cloned().unwrap_or_default());
            let items = move || props.tenants.with(|t| props.roles.with(|r| t.iter().enumerate().filter(|(_, x)| x.to_lowercase().contains(&query.get().to_lowercase()))
                .map(|(i, x)| SelectItem::new(i.to_string(), SharedString::from(format!("{x} · {}", r.get(i).cloned().unwrap_or_default())))).collect::<Vec<_>>()));
            stack().variant(StackVariant::Row)
                .child(
                    avatar().name(Prop::bind(name)).variant(AvatarVariant::Square).size(Size::Small)
                )
                .child(
                    popover().trigger(Prop::bind(name)).title(copy::TN_TITLE()).close(copy::TN_CLOSE())
                        .variant(Prop::bind(move || match props.variant.get() { TenantSwitcherVariant::Card => PopoverVariant::Card, TenantSwitcherVariant::Ink => PopoverVariant::Ink }))
                        .child(
                            search_field().label(copy::TN_FIND()).placeholder(copy::TN_FIND_HINT()).clear(copy::TN_CLEAR()).size(Size::Small).on_change(move |v: &String| query.set(v.clone()))
                        )
                        .child(
                            list_box().label(copy::TN_LABEL()).items(Prop::bind(items)).value(Prop::bind(move || Some(SharedString::from(props.current.get().to_string())))).variant(ListBoxVariant::Quiet).size(Size::Small)
                                .on_change(move |v: &String| { if let Ok(i) = v.parse::<u32>() { cx.emit(TenantSwitcherEvent::Switch(i)) } })
                        )
                        .child(
                            button().label(copy::TN_CREATE()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(TenantSwitcherEvent::Create))
                        )
                )
                .child(
                    badge().label(Prop::bind(move || props.roles.with(|r| r.get(props.current.get() as usize).cloned().unwrap_or_default()))).variant(BadgeVariant::Outline).size(Size::Small)
                )
        })
    })
}
