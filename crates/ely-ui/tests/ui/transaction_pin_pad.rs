//! 0578 TransactionPinPad: generated from compose; renders and answers its checks.

use ely_nsh_banking::{transaction_pin_pad};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(transaction_pin_pad().length(4).on_complete(move |p: &String| said.set(format!("pin {p}").into())))))
}

#[test]
fn transaction_pin_pad_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:1").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:9").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:0").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:4").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pin 1904").unwrap(), "missing {}; on screen: {:?}", "text:said:pin 1904", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PN_DELETE".into(), "QV0S0".into()), ("PN_FORGOT".into(), "QV1S0".into()), ("PN_LABEL".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(transaction_pin_pad().length(4).on_complete(move |p: &String| said.set(format!("pin {p}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(transaction_pin_pad().length(4).on_complete(move |p: &String| said.set(format!("pin {p}").into())))))
}

#[test]
fn transaction_pin_pad_overrides_copy() {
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
