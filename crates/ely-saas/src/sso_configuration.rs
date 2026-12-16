//! 1093 SsoConfiguration: connecting a SAML identity provider: the provider, its sign-in URL and issuer, the signing certificate pasted in, the callback URL to give it, and a switch to require SSO. (compose ffc44666)

use ely_nsh_base::{FormVariant, SelectItem, Size, TextFieldVariant, form, input_affix, select, switch, text_area, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SsoConfiguration`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SsoConfigurationProps {
    /// The identity providers known.
    #[prop(default)]
    pub providers: Prop<Vec<SharedString>>,
    /// The URL the provider sends people back to.
    #[prop(default)]
    pub callback: Prop<SharedString>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<SsoConfigurationVariant>,
    /// The fields' height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`SsoConfiguration`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SsoConfigurationVariant {
    /// A sheet with a header rule.
    #[default]
    Sheet,
    /// Fields only.
    Bare,
}

/// What a [`SsoConfiguration`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SsoConfigurationEvent {
    /// The connection was saved.
    #[args(provider, url, issuer, certificate, enforce)]
    Save(u32, String, String, String, bool),
    /// A test sign-in was asked for.
    Test,
}

/// connecting a SAML identity provider: the provider, its sign-in URL and issuer, the signing certificate pasted in, the callback URL to give it, and a switch to require SSO.
#[component]
pub fn SsoConfiguration(props: SsoConfigurationProps, cx: Scope<SsoConfigurationEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let provider = signal(None::<SharedString>);
            let url = signal(String::new());
            let issuer = signal(String::new());
            let cert = signal(String::new());
            let enforce = signal(false);
            form().title(copy::SO_TITLE()).submit(copy::SO_SAVE()).reset(copy::SO_TEST())
                .variant(Prop::bind(move || match props.variant.get() { SsoConfigurationVariant::Sheet => FormVariant::Sheet, SsoConfigurationVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(SsoConfigurationEvent::Save(provider.get().and_then(|p| p.parse().ok()).unwrap_or(0), url.get(), issuer.get(), cert.get(), enforce.get())))
                .on_reset(move || cx.emit(SsoConfigurationEvent::Test))
                .child(
                    select().label(copy::SO_PROVIDER()).items(Prop::bind(move || props.providers.get().into_iter().enumerate().map(|(i, p)| SelectItem::new(i.to_string(), p)).collect::<Vec<_>>())).value(Prop::bind(move || provider.get())).placeholder(copy::SO_PICK()).size(props.size)
                        .on_change(move |v: &String| provider.set(Some(v.clone().into())))
                )
                .child(
                    text_field().label(copy::SO_URL()).placeholder(copy::SO_URL_HINT()).variant(TextFieldVariant::Url).size(props.size).on_change(move |v: &String| url.set(v.clone()))
                )
                .child(
                    text_field().label(copy::SO_ISSUER()).size(props.size).on_change(move |v: &String| issuer.set(v.clone()))
                )
                .child(
                    text_area().label(copy::SO_CERT()).placeholder(copy::SO_CERT_HINT()).on_change(move |v: &String| cert.set(v.clone()))
                )
                .child(
                    input_affix().label(copy::SO_CALLBACK()).value(props.callback).hint(copy::SO_CALLBACK_HINT()).size(props.size).disabled(true)
                )
                .child(
                    switch().label(copy::SO_ENFORCE()).hint(copy::SO_ENFORCE_HINT()).on(copy::SO_ON()).off(copy::SO_OFF()).on_change(move |v: &bool| enforce.set(*v))
                )
        })
    })
}
