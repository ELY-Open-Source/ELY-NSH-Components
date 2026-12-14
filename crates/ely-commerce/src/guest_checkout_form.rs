//! 0640 GuestCheckoutForm: checking out without an account: an email for the receipt, a tick that opens a password box to make an account of it, or a sign-in link. (compose bb3b4726)

use ely_nsh_base::{FormVariant, PasswordFieldVariant, TextFieldVariant, checkbox, form, link, password_field, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GuestCheckoutForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GuestCheckoutFormProps {
    /// The email to start with.
    #[prop(default)]
    pub email: Prop<SharedString>,
    /// Why the email is refused; empty when it is fine.
    #[prop(default)]
    pub error: Prop<SharedString>,
    /// The form is being sent.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<GuestCheckoutFormVariant>,
}

/// The looks of [`GuestCheckoutForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GuestCheckoutFormVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// A bare form.
    Bare,
}

/// What a [`GuestCheckoutForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GuestCheckoutFormEvent {
    /// The guest went on, with an account or not.
    #[args(email, account)]
    Submit(String, bool),
    /// Signing in was asked for.
    SignIn,
}

/// checking out without an account: an email for the receipt, a tick that opens a password box to make an account of it, or a sign-in link.
#[component]
pub fn GuestCheckoutForm(props: GuestCheckoutFormProps, cx: Scope<GuestCheckoutFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let email = signal(String::new());
            effect(move || email.set(props.email.get().to_string()));
            let account = signal(false);
            let password = dynamic(move || if account.get() {
                password_field().label(copy::GC_PASSWORD()).hint(copy::GC_PASSWORD_HINT()).reveal(copy::GC_REVEAL()).variant(PasswordFieldVariant::New).into_element()
            } else { stack().into_element() });
            form().title(copy::GC_TITLE()).submit(copy::GC_SUBMIT()).message(props.error).loading(props.loading).invalid(Prop::bind(move || !props.error.with(|e| e.is_empty())))
                .variant(Prop::bind(move || match props.variant.get() { GuestCheckoutFormVariant::Sheet => FormVariant::Sheet, GuestCheckoutFormVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(GuestCheckoutFormEvent::Submit(email.get(), account.get())))
                .child(
                    text_field().label(copy::GC_EMAIL()).hint(copy::GC_EMAIL_HINT()).variant(TextFieldVariant::Email).value(props.email).on_change(move |v: &String| email.set(v.clone()))
                )
                .child(
                    checkbox().label(copy::GC_ACCOUNT()).hint(copy::GC_ACCOUNT_HINT()).checked(Prop::bind(move || account.get())).on_change(move |v: &bool| account.set(*v))
                )
                .child(
                    password
                )
                .child(
                    link().text(copy::GC_SIGN_IN()).on_press(move || cx.emit(GuestCheckoutFormEvent::SignIn))
                )
        })
    })
}
