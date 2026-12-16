//! 1096 SessionManager: where an account is signed in: each device with its place and last activity, this one tagged, a revoke key that asks first, and a key to sign out everywhere else. (compose ffc44666)

use ely_nsh_base::{ButtonVariant, InlineConfirmVariant, ListVariant, Size, StackVariant, button, inline_confirm, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SessionManager`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SessionManagerProps {
    /// The signed-in devices.
    #[prop(default)]
    pub devices: Prop<Vec<SharedString>>,
    /// Where each signed in from.
    #[prop(default)]
    pub places: Prop<Vec<SharedString>>,
    /// When each was last active.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// This device.
    #[prop(default)]
    pub current: Prop<u32>,
    /// Plain or numbered rows.
    #[prop(default)]
    pub variant: Prop<SessionManagerVariant>,
}

/// The looks of [`SessionManager`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SessionManagerVariant {
    /// Plain rows.
    #[default]
    Rows,
    /// Numbered rows.
    Index,
}

/// What a [`SessionManager`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SessionManagerEvent {
    /// A session was signed out.
    #[args(session)]
    Revoke(u32),
    /// Signing out every other session was asked for.
    Others,
}

/// where an account is signed in: each device with its place and last activity, this one tagged, a revoke key that asks first, and a key to sign out everywhere else.
#[component]
pub fn SessionManager(props: SessionManagerProps, cx: Scope<SessionManagerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(None::<u32>);
            stack().variant(StackVariant::Column)
                .child(
                    list().label(copy::SM_LABEL()).items(props.devices).empty(copy::SM_EMPTY()).size(Size::Small)
                        .descriptions(Prop::bind(move || props.places.with(|p| p.iter().enumerate().map(|(i, place)| SharedString::from(if i as u32 == props.current.get() { copy::SM_THIS().replace("{place}", place) } else { copy::SM_SEEN().replace("{place}", place).replace("{time}", &props.times.with(|t| t.get(i).cloned().unwrap_or_default())) })).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { SessionManagerVariant::Rows => ListVariant::Rows, SessionManagerVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| at.set(Some(*i)))
                )
                .child(
                    inline_confirm().action(Prop::bind(move || SharedString::from(copy::SM_REVOKE().replace("{device}", &at.get().and_then(|i| props.devices.with(|d| d.get(i as usize).cloned())).unwrap_or_default()))))
                        .prompt(copy::SM_SURE()).confirm(copy::SM_YES()).cancel(copy::SM_NO()).done(copy::SM_DONE()).variant(InlineConfirmVariant::Danger)
                        .on_confirm(move || { if let Some(i) = at.get() { cx.emit(SessionManagerEvent::Revoke(i)) } })
                )
                .child(
                    button().label(copy::SM_OTHERS()).variant(ButtonVariant::Outline).on_press(move || cx.emit(SessionManagerEvent::Others))
                )
        })
    })
}
