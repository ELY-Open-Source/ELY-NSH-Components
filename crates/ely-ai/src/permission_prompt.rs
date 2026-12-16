//! 2553 PermissionPrompt: a tool asking for access: which tool and what it may reach, the choice to allow once, always or deny, and a key to answer. (compose 20975926)

use ely_nsh_base::{ButtonVariant, HeadingVariant, RadioGroupVariant, StackVariant, TextVariant, button, heading, radio_group, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PermissionPrompt`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PermissionPromptProps {
    /// The tool asking.
    #[prop(default)]
    pub tool: Prop<SharedString>,
    /// What it may reach.
    #[prop(default)]
    pub scope: Prop<SharedString>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<PermissionPromptVariant>,
}

/// The looks of [`PermissionPrompt`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PermissionPromptVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`PermissionPrompt`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PermissionPromptEvent {
    /// 0 once, 1 always, 2 deny.
    #[args(choice)]
    Decide(u32),
}

/// a tool asking for access: which tool and what it may reach, the choice to allow once, always or deny, and a key to answer.
#[component]
pub fn PermissionPrompt(props: PermissionPromptProps, cx: Scope<PermissionPromptEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let pick = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    heading().variant(HeadingVariant::Section).text(Prop::bind(move || SharedString::from(copy::PM_TITLE().replace("{tool}", &props.tool.get()))))
                )
                .child(
                    text().text(props.scope).variant(TextVariant::Muted)
                )
                .child(
                    radio_group().label(copy::PM_CHOICE()).items(split(copy::PM_CHOICES())).hints(split(copy::PM_HINTS())).value(Prop::bind(move || pick.get())).on_change(move |i: &u32| pick.set(*i))
                        .variant(Prop::bind(move || match props.variant.get() { PermissionPromptVariant::List => RadioGroupVariant::List, PermissionPromptVariant::Card => RadioGroupVariant::Card }))
                )
                .child(
                    button().label(copy::PM_ANSWER()).variant(ButtonVariant::Primary).on_press(move || cx.emit(PermissionPromptEvent::Decide(pick.get_untracked())))
                )
        })
    })
}
