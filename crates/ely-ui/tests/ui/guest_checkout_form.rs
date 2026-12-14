//! 0640 GuestCheckoutForm: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{GuestCheckoutFormEvent, guest_checkout_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(guest_checkout_form().email("ana@nord.example").on_submit(move |e: &GuestCheckoutFormEvent| if let GuestCheckoutFormEvent::Submit(e, a) = e { said.set(format!("guest {e} {a}").into()) })))
}

#[test]
fn guest_checkout_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CONTINUE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:guest ana@nord.example false").unwrap(), "missing {}; on screen: {:?}", "text:said:guest ana@nord.example false", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GC_ACCOUNT".into(), "QV0S0".into()), ("GC_ACCOUNT_HINT".into(), "QV1S0".into()), ("GC_EMAIL".into(), "QV2S0".into()), ("GC_EMAIL_HINT".into(), "QV3S0".into()), ("GC_PASSWORD".into(), "QV4S0".into()), ("GC_PASSWORD_HINT".into(), "QV5S0".into()), ("GC_REVEAL".into(), "QV6S0".into()), ("GC_SIGN_IN".into(), "QV7S0".into()), ("GC_SUBMIT".into(), "QV8S0".into()), ("GC_TITLE".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(guest_checkout_form().email("ana@nord.example").on_submit(move |e: &GuestCheckoutFormEvent| if let GuestCheckoutFormEvent::Submit(e, a) = e { said.set(format!("guest {e} {a}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(guest_checkout_form().email("ana@nord.example").on_submit(move |e: &GuestCheckoutFormEvent| if let GuestCheckoutFormEvent::Submit(e, a) = e { said.set(format!("guest {e} {a}").into()) })))
}

#[test]
fn guest_checkout_form_overrides_copy() {
    let pre_app = crate::start_bare::<PreCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let pre = crate::screen_texts(&pre_app);
    let mut live = crate::start_bare::<LiveCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let before = crate::screen_texts(&live);
    live.press_key("ctrl+shift+f12").unwrap();
    assert!(live.settle(), "the app never settled");
    let after = crate::screen_texts(&live);
    assert_eq!(after, pre, "live override diverged from pre-set mount");
    assert_ne!(after, before, "overriding copy did not change visible text");
    assert!(after.iter().any(|t| t.to_uppercase().contains("QV")), "missing override token on screen: {after:?}");
}
