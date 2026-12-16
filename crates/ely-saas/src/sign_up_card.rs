//! 1048 SignUpCard: creating an account: what the trial includes on an ink panel beside the name, email and password with a strength meter, and a way to sign in instead. (compose ffc44666)

use ely_nsh_base::{ListVariant, PanelVariant, SignupFormEvent, SignupFormVariant, Size, StackVariant, link, list, panel, signup_form, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SignUpCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SignUpCardProps {
    /// The product's name.
    #[prop(default)]
    pub brand: Prop<SharedString>,
    /// What the trial includes.
    #[prop(default)]
    pub perks: Prop<Vec<SharedString>>,
    /// A card or bare fields.
    #[prop(default)]
    pub variant: Prop<SignUpCardVariant>,
}

/// The looks of [`SignUpCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SignUpCardVariant {
    /// A framed card.
    #[default]
    Card,
    /// Fields on the page.
    Bare,
}

/// What a [`SignUpCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SignUpCardEvent {
    /// Every field is valid and the account was asked for.
    #[args(name, email, password)]
    Submit(String, String, String),
    /// Signing in instead was asked for.
    SignIn,
}

/// creating an account: what the trial includes on an ink panel beside the name, email and password with a strength meter, and a way to sign in instead.
#[component]
pub fn SignUpCard(props: SignUpCardProps, cx: Scope<SignUpCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    panel().title(props.brand).meta(copy::SU_TRIAL()).variant(PanelVariant::Ink)
                        .child(
                            list().label(copy::SU_PERKS()).items(props.perks).empty(copy::SU_NONE()).variant(ListVariant::Index).size(Size::Small)
                        )
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            signup_form().title(copy::SU_TITLE()).labels(split(copy::SU_FIELDS())).strength(split(copy::SU_STRENGTH())).strength_label(copy::SU_STRENGTH_LABEL()).errors(split(copy::SU_ERRORS())).submit(copy::SU_SUBMIT())
                                .variant(Prop::bind(move || match props.variant.get() { SignUpCardVariant::Card => SignupFormVariant::Card, SignUpCardVariant::Bare => SignupFormVariant::Bare }))
                                .on_submit(move |e: &SignupFormEvent| { let SignupFormEvent::Submit(name, email, pass) = e; cx.emit(SignUpCardEvent::Submit(name.clone(), email.clone(), pass.clone())) })
                        )
                        .child(
                            link().text(copy::SU_SIGN_IN()).on_press(move || cx.emit(SignUpCardEvent::SignIn))
                        )
                )
        })
    })
}
