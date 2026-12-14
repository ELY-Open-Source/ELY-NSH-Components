//! 0677 NewsletterSignup: joining the mailing list: an email box, a consent tick, a subscribe key that works while it sends, then a thanks in its place. (compose bb3b4726)

use ely_nsh_base::{CalloutVariant, LoadingButtonVariant, PanelVariant, StackVariant, TextFieldVariant, TextVariant, callout, checkbox, loading_button, panel, stack, text, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NewsletterSignup`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NewsletterSignupProps {
    /// The address is being sent.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Why the address was refused; empty when it is fine.
    #[prop(default)]
    pub error: Prop<SharedString>,
    /// A ruled or ink panel.
    #[prop(default)]
    pub variant: Prop<NewsletterSignupVariant>,
}

/// The looks of [`NewsletterSignup`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NewsletterSignupVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An inverted panel.
    Ink,
}

/// What a [`NewsletterSignup`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NewsletterSignupEvent {
    /// The address was sent.
    #[args(email)]
    Subscribe(String),
}

/// joining the mailing list: an email box, a consent tick, a subscribe key that works while it sends, then a thanks in its place.
#[component]
pub fn NewsletterSignup(props: NewsletterSignupProps, cx: Scope<NewsletterSignupEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let email = signal(String::new());
            let agreed = signal(false);
            let sent = signal(false);
            let inside = dynamic(move || if sent.get() && props.error.with(|e| e.is_empty()) && !props.loading.get() {
                callout().title(copy::NL_THANKS()).body(SharedString::from(copy::NL_THANKS_BODY().replace("{email}", &email.get()))).variant(CalloutVariant::Note).into_element()
            } else {
                stack().variant(StackVariant::Column)
                    .child(text().text(copy::NL_BODY()).variant(TextVariant::Body))
                    .child(text_field().label(copy::NL_EMAIL()).variant(TextFieldVariant::Email).hint(props.error.get()).invalid(!props.error.with(|e| e.is_empty())).value(email.get())
                        .on_change(move |v: &String| email.set(v.clone())))
                    .child(checkbox().label(copy::NL_AGREE()).checked(agreed.get()).on_change(move |v: &bool| agreed.set(*v)))
                    .child(loading_button().label(copy::NL_SUBSCRIBE()).loading(props.loading.get()).variant(LoadingButtonVariant::Primary)
                        .on_press(move || if agreed.get() { sent.set(true); cx.emit(NewsletterSignupEvent::Subscribe(email.get())) }))
                    .into_element()
            });
            panel().title(copy::NL_TITLE())
                .variant(Prop::bind(move || match props.variant.get() { NewsletterSignupVariant::Ruled => PanelVariant::Ruled, NewsletterSignupVariant::Ink => PanelVariant::Ink }))
                .child(inside)
        })
    })
}
