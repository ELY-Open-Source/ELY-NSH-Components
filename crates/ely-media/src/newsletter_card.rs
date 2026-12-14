//! 1975 NewsletterCard: a newsletter sign-up: its name, how often it comes and a line about it, an email field and the sign-up key, then a thank-you. (compose 91068e5b)

use ely_nsh_base::{CardVariant, FormVariant, StackVariant, TextFieldVariant, TextVariant, card, form, stack, text, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NewsletterCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NewsletterCardProps {
    /// The newsletter.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// How often it comes.
    #[prop(default)]
    pub cadence: Prop<SharedString>,
    /// What it is about.
    #[prop(default)]
    pub pitch: Prop<SharedString>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<NewsletterCardVariant>,
}

/// The looks of [`NewsletterCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NewsletterCardVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Bare.
    Bare,
}

/// What a [`NewsletterCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NewsletterCardEvent {
    /// An address signed up.
    #[args(email)]
    SignUp(String),
}

/// a newsletter sign-up: its name, how often it comes and a line about it, an email field and the sign-up key, then a thank-you.
#[component]
pub fn NewsletterCard(props: NewsletterCardProps, cx: Scope<NewsletterCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let email = signal(SharedString::default());
            let done = signal(false);
            let bad = signal(false);
            card().title(props.name).meta(props.cadence).variant(CardVariant::Rail)
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            text().text(props.pitch).variant(TextVariant::Body)
                        )
                        .child(
                            form().title(copy::NL_FORM()).submit(copy::NL_SIGN_UP()).reset(copy::NL_CLEAR())
                                .message(Prop::bind(move || SharedString::from(if done.get() { copy::NL_THANKS() } else if bad.get() { copy::NL_BAD() } else { SharedString::default() })))
                                .invalid(Prop::bind(move || bad.get()))
                                .variant(Prop::bind(move || match props.variant.get() { NewsletterCardVariant::Sheet => FormVariant::Sheet, NewsletterCardVariant::Bare => FormVariant::Bare }))
                                .on_submit(move || { let e = email.get_untracked(); let ok = e.contains('@'); bad.set(!ok); done.set(ok); if ok { cx.emit(NewsletterCardEvent::SignUp(e.to_string())) } })
                                .on_reset(move || { email.set(SharedString::default()); bad.set(false); done.set(false) })
                                .child(
                                    text_field().label(copy::NL_EMAIL()).value(Prop::bind(move || email.get())).placeholder(copy::NL_HINT()).variant(TextFieldVariant::Email)
                                        .on_change(move |v: &String| email.set(v.clone().into()))
                                )
                        )
                )
        })
    })
}
