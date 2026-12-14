//! 1950 LinkedAccounts: other accounts tied to this one: each service with the account linked or a connect key, and a disconnect key that asks first. (compose 514165b9)

use ely_nsh_base::{ButtonVariant, InlineConfirmVariant, LogoVariant, PanelVariant, Size, StackVariant, button, inline_confirm, label, logo, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LinkedAccounts`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LinkedAccountsProps {
    /// The services.
    #[prop(default)]
    pub services: Prop<Vec<SharedString>>,
    /// Each service's linked account; empty when not linked.
    #[prop(default)]
    pub handles: Prop<Vec<SharedString>>,
    /// Ruled or ink panel.
    #[prop(default)]
    pub variant: Prop<LinkedAccountsVariant>,
}

/// The looks of [`LinkedAccounts`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LinkedAccountsVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An ink panel.
    Ink,
}

/// What a [`LinkedAccounts`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LinkedAccountsEvent {
    /// A service was linked.
    #[args(service)]
    Connect(u32),
    /// A service was unlinked.
    #[args(service)]
    Disconnect(u32),
}

/// other accounts tied to this one: each service with the account linked or a connect key, and a disconnect key that asks first.
#[component]
pub fn LinkedAccounts(props: LinkedAccountsProps, cx: Scope<LinkedAccountsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.services.get().into_iter().enumerate().map(move |(i, s)| { let i = i as u32;
              let handle = props.handles.with(|h| h.get(i as usize).cloned().unwrap_or_default());
              stack().variant(StackVariant::Row)
                .child(logo().mark(SharedString::from(s.chars().take(2).collect::<String>().to_uppercase())).label(s.clone()).variant(LogoVariant::Stamp).size(Size::Small))
                .child(label().text(s.clone()).note(if handle.is_empty() { SharedString::from(copy::LA_NOT_LINKED()) } else { handle.clone() }))
                .child(if handle.is_empty() { button().label(copy::LA_CONNECT()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(LinkedAccountsEvent::Connect(i))).into_element() } else {
                  inline_confirm().action(copy::LA_DISCONNECT()).prompt(SharedString::from(copy::LA_ASK().replace("{service}", &s))).confirm(copy::LA_YES()).cancel(copy::LA_CANCEL()).done(copy::LA_DONE()).variant(InlineConfirmVariant::Plain).size(Size::Small)
                    .on_confirm(move || cx.emit(LinkedAccountsEvent::Disconnect(i))).into_element() }) })).into_element());
            panel().title(copy::LA_TITLE()).meta(copy::LA_META())
                .variant(Prop::bind(move || match props.variant.get() { LinkedAccountsVariant::Ruled => PanelVariant::Ruled, LinkedAccountsVariant::Ink => PanelVariant::Ink }))
                .child(
                    rows
                )
        })
    })
}
