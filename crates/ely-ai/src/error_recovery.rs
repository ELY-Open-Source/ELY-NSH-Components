//! 2562 ErrorRecovery: an error the agent cannot get past: what went wrong and its code, the ways to go on, and a key to go on that way. (compose 20975926)

use ely_nsh_base::{ButtonVariant, CalloutVariant, CodeVariant, RadioGroupVariant, StackVariant, button, callout, code, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ErrorRecovery`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ErrorRecoveryProps {
    /// What went wrong.
    #[prop(default)]
    pub error: Prop<SharedString>,
    /// The error code.
    #[prop(default)]
    pub code: Prop<SharedString>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<ErrorRecoveryVariant>,
}

/// The looks of [`ErrorRecovery`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ErrorRecoveryVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`ErrorRecovery`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ErrorRecoveryEvent {
    /// A way on was picked.
    #[args(choice)]
    Recover(u32),
}

/// an error the agent cannot get past: what went wrong and its code, the ways to go on, and a key to go on that way.
#[component]
pub fn ErrorRecovery(props: ErrorRecoveryProps, cx: Scope<ErrorRecoveryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let pick = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    callout().title(copy::ER_TITLE()).body(props.error).variant(CalloutVariant::Warning)
                )
                .child(
                    code().text(props.code).variant(CodeVariant::Ink)
                )
                .child(
                    radio_group().label(copy::ER_CHOICE()).items(split(copy::ER_CHOICES())).value(Prop::bind(move || pick.get())).on_change(move |i: &u32| pick.set(*i))
                        .variant(Prop::bind(move || match props.variant.get() { ErrorRecoveryVariant::List => RadioGroupVariant::List, ErrorRecoveryVariant::Card => RadioGroupVariant::Card }))
                )
                .child(
                    button().label(copy::ER_GO()).variant(ButtonVariant::Primary).on_press(move || cx.emit(ErrorRecoveryEvent::Recover(pick.get_untracked())))
                )
        })
    })
}
