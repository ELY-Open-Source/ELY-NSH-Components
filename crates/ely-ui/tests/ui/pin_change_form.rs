//! 0518 PinChangeForm: generated from compose; renders and answers its checks.

use ely_nsh_banking::{pin_change_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pin_change_form().length(4)))
}

#[test]
fn pin_change_form_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NEW PIN").unwrap(), "missing {}; on screen: {:?}", "text:NEW PIN", app.screen().texts());
    assert!(app.screen().matches("text:Enter all four digits.").unwrap(), "missing {}; on screen: {:?}", "text:Enter all four digits.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PC_AGAIN".into(), "QV0S0".into()), ("PC_CURRENT".into(), "QV1S0".into()), ("PC_INCOMPLETE".into(), "QV2S0".into()), ("PC_MISMATCH".into(), "QV3S0".into()), ("PC_NEW".into(), "QV4S0".into()), ("PC_SAME".into(), "QV5S0".into()), ("PC_SUBMIT".into(), "QV6S0".into()), ("PC_TITLE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pin_change_form().length(4)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pin_change_form().length(4)))
}

#[test]
fn pin_change_form_overrides_copy() {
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
