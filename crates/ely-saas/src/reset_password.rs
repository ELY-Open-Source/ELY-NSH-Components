//! 1050 ResetPassword: choosing a new password: typed twice, each rule on a list that reads met or missing as it is typed, and a save key that waits for every rule. (compose ffc44666)

use ely_nsh_base::{ButtonVariant, HeadingVariant, ListVariant, PasswordFieldVariant, Size, StackVariant, button, heading, list, password_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ResetPassword`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ResetPasswordProps {
    /// The fewest characters allowed.
    #[prop(default)]
    pub min: Prop<u32>,
    /// Plain or numbered rules.
    #[prop(default)]
    pub variant: Prop<ResetPasswordVariant>,
    /// The fields' height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`ResetPassword`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ResetPasswordVariant {
    /// Plain rules.
    #[default]
    Rows,
    /// Numbered rules.
    Index,
}

/// What a [`ResetPassword`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ResetPasswordEvent {
    /// The new password was saved.
    #[args(password)]
    Reset(String),
}

/// choosing a new password: typed twice, each rule on a list that reads met or missing as it is typed, and a save key that waits for every rule.
#[component]
pub fn ResetPassword(props: ResetPasswordProps, cx: Scope<ResetPasswordEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let pass = signal(String::new());
            let again = signal(String::new());
            let met = move || { let p = pass.get(); vec![p.chars().count() as u32 >= props.min.get(), p.chars().any(|c| c.is_ascii_digit()), p.chars().any(|c| c.is_uppercase()), !p.is_empty() && p == again.get()] };
            let rules = move || ely_nsh_base::copy::parts(copy::RP_RULE_NAMES()).into_iter().map(|r| SharedString::from(r.replace("{n}", &props.min.get().to_string()))).collect::<Vec<_>>();
            let states = move || met().into_iter().map(|m| SharedString::from(if m { copy::RP_MET() } else { copy::RP_MISSING() })).collect::<Vec<_>>();
            let differ = move || !again.get().is_empty() && again.get() != pass.get();
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::RP_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    password_field().label(copy::RP_NEW()).hint(copy::RP_HINT()).reveal(copy::RP_REVEAL()).variant(PasswordFieldVariant::New).size(props.size).on_change(move |v: &String| pass.set(v.clone()))
                )
                .child(
                    password_field().label(copy::RP_AGAIN()).reveal(copy::RP_REVEAL()).variant(PasswordFieldVariant::New).size(props.size)
                        .invalid(Prop::bind(differ)).hint(Prop::bind(move || SharedString::from(if differ() { copy::RP_DIFFER() } else { SharedString::default() })))
                        .on_change(move |v: &String| again.set(v.clone()))
                )
                .child(
                    list().label(copy::RP_RULES()).items(Prop::bind(rules)).descriptions(Prop::bind(states)).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ResetPasswordVariant::Rows => ListVariant::Rows, ResetPasswordVariant::Index => ListVariant::Index }))
                )
                .child(
                    button().label(copy::RP_SAVE()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || !met().into_iter().all(|m| m))).on_press(move || cx.emit(ResetPasswordEvent::Reset(pass.get())))
                )
        })
    })
}
