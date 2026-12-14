//! 0580 LoginHistory: sign-ins and security changes on a filtered log, earlier entries loaded on request, the account secured if one looks wrong. (compose 4b766c6f)

use ely_nsh_base::{ActivityLogVariant, ButtonVariant, StackVariant, activity_log, button, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LoginHistory`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LoginHistoryProps {
    /// The device behind each entry.
    #[prop(default)]
    pub devices: Prop<Vec<SharedString>>,
    /// What happened in each entry.
    #[prop(default)]
    pub events: Prop<Vec<SharedString>>,
    /// Each entry's kind, one of the filter words after the first.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// Each entry's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// A ledger or lines.
    #[prop(default)]
    pub variant: Prop<LoginHistoryVariant>,
}

/// The looks of [`LoginHistory`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LoginHistoryVariant {
    /// A ledger.
    #[default]
    Ledger,
    /// Lines.
    Lines,
}

/// What a [`LoginHistory`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LoginHistoryEvent {
    /// Earlier entries were asked for.
    Earlier,
    /// Securing the account was asked for.
    Secure,
}

/// sign-ins and security changes on a filtered log, earlier entries loaded on request, the account secured if one looks wrong.
#[component]
pub fn LoginHistory(props: LoginHistoryProps, cx: Scope<LoginHistoryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    activity_log().label(copy::LH_TITLE()).actors(props.devices).actions(props.events).kinds(props.kinds).times(props.times).labels(split(copy::LH_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { LoginHistoryVariant::Ledger => ActivityLogVariant::Ledger, LoginHistoryVariant::Lines => ActivityLogVariant::Lines }))
                        .on_earlier(move || cx.emit(LoginHistoryEvent::Earlier))
                )
                .child(
                    button().label(copy::LH_SECURE()).variant(ButtonVariant::Outline).on_press(move || cx.emit(LoginHistoryEvent::Secure))
                )
        })
    })
}
