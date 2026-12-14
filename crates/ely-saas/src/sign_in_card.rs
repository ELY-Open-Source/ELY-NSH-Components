//! 1045 SignInCard: signing in to a product: its mark, the id and password with keep-signed-in and a forgotten-password link, and a way to create an account instead. (compose 3f0af7ff)

use ely_nsh_base::{LoginFormEvent, LoginFormVariant, LogoVariant, Size, StackVariant, TextVariant, link, login_form, logo, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SignInCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SignInCardProps {
    /// The product's mark.
    #[prop(default)]
    pub brand: Prop<SharedString>,
    /// Why the last attempt failed; empty shows none.
    #[prop(default)]
    pub error: Prop<SharedString>,
    /// Signing in: the key spins and the fields wait.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// A card or bare fields.
    #[prop(default)]
    pub variant: Prop<SignInCardVariant>,
}

/// The looks of [`SignInCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SignInCardVariant {
    /// A framed card.
    #[default]
    Card,
    /// Fields on the page.
    Bare,
}

/// What a [`SignInCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SignInCardEvent {
    /// Signing in was asked for.
    #[args(id, password, keep)]
    Submit(String, String, bool),
    /// The forgotten-password link was pressed.
    Forgot,
    /// Creating an account was asked for.
    Join,
}

/// signing in to a product: its mark, the id and password with keep-signed-in and a forgotten-password link, and a way to create an account instead.
#[component]
pub fn SignInCard(props: SignInCardProps, cx: Scope<SignInCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Center)
                .child(
                    logo().mark(props.brand).label(props.brand).variant(LogoVariant::Mark).size(Size::Small)
                )
                .child(
                    login_form().title(copy::SI_TITLE()).labels(split(copy::SI_FIELDS())).submit(copy::SI_SUBMIT()).error(props.error).loading(props.loading)
                        .variant(Prop::bind(move || match props.variant.get() { SignInCardVariant::Card => LoginFormVariant::Card, SignInCardVariant::Bare => LoginFormVariant::Bare }))
                        .on_submit(move |e: &LoginFormEvent| if let LoginFormEvent::Submit(id, pass, keep) = e { cx.emit(SignInCardEvent::Submit(id.clone(), pass.clone(), *keep)) })
                        .on_forgot(move || cx.emit(SignInCardEvent::Forgot))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            text().text(copy::SI_NEW()).variant(TextVariant::Muted)
                        )
                        .child(
                            link().text(copy::SI_JOIN()).on_press(move || cx.emit(SignInCardEvent::Join))
                        )
                )
        })
    })
}
