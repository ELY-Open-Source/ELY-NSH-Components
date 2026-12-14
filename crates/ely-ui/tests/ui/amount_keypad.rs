//! 0496 AmountKeypad: generated from compose; renders and answers its checks.

use ely_nsh_banking::{amount_keypad};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(amount_keypad().currency("USD").max(100.0).on_done(move |v: &f64| said.set(format!("done {v:.2}").into()))))
}

#[test]
fn amount_keypad_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:4").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:2").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:.").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:5").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:CONTINUE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:done 42.50").unwrap(), "missing {}; on screen: {:?}", "text:said:done 42.50", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AK_AMOUNT".into(), "QV0S0".into()), ("AK_DELETE".into(), "QV1S0".into()), ("AK_DONE".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(amount_keypad().currency("USD").max(100.0).on_done(move |v: &f64| said.set(format!("done {v:.2}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(amount_keypad().currency("USD").max(100.0).on_done(move |v: &f64| said.set(format!("done {v:.2}").into()))))
}

#[test]
fn amount_keypad_overrides_copy() {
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
