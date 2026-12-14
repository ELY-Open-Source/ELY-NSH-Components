//! 0791 RedirectDeliveryForm: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{RedirectDeliveryFormEvent, redirect_delivery_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(redirect_delivery_form().on_redirect(move |e: &RedirectDeliveryFormEvent| { let RedirectDeliveryFormEvent::Redirect(c, _) = e; said.set(format!("redirect {c}").into()) })))
}

#[test]
fn redirect_delivery_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:HOLD AT DEPOT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Parcel will be held at the local depot for 7 days.").unwrap(), "missing {}; on screen: {:?}", "text:Parcel will be held at the local depot for 7 days.", app.screen().texts());
    app.press("text:SAVE INSTRUCTION").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:redirect 3").unwrap(), "missing {}; on screen: {:?}", "text:said:redirect 3", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RX_ADDRESS".into(), "QV0S0".into()), ("RX_CHECKED".into(), "QV1S0 {item}".into()), ("RX_CHOICE".into(), "QV2S0".into()), ("RX_CHOICES".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("RX_FIELDS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4".into()), ("RX_HOLD".into(), "QV5S0".into()), ("RX_LOCKER".into(), "QV6S0".into()), ("RX_NEIGHBOUR".into(), "QV7S0".into()), ("RX_NEIGHBOUR_HINT".into(), "QV8S0".into()), ("RX_PICK".into(), "QV9S0".into()), ("RX_SUBMIT".into(), "QV10S0".into()), ("RX_TITLE".into(), "QV11S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(redirect_delivery_form().on_redirect(move |e: &RedirectDeliveryFormEvent| { let RedirectDeliveryFormEvent::Redirect(c, _) = e; said.set(format!("redirect {c}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(redirect_delivery_form().on_redirect(move |e: &RedirectDeliveryFormEvent| { let RedirectDeliveryFormEvent::Redirect(c, _) = e; said.set(format!("redirect {c}").into()) })))
}

#[test]
fn redirect_delivery_form_overrides_copy() {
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
