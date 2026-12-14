//! 0633 CheckoutStepper: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{checkout_stepper};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(checkout_stepper().steps(vec!["CART".into(), "SHIP".into(), "PAY".into()]).on_change(move |i: &u32| said.set(format!("step {i}").into()))))
}

#[test]
fn checkout_stepper_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CONTINUE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:step 1").unwrap(), "missing {}; on screen: {:?}", "text:said:step 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CK_BACK".into(), "QV0S0".into()), ("CK_CONTINUE".into(), "QV1S0".into()), ("CK_DONE".into(), "QV2S0".into()), ("CK_NEXT".into(), "QV3S0".into()), ("CK_NOW".into(), "QV4S0".into()), ("CK_STEP".into(), "QV5S0 {n} {total} {name} {state}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(checkout_stepper().steps(vec!["CART".into(), "SHIP".into(), "PAY".into()]).on_change(move |i: &u32| said.set(format!("step {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(checkout_stepper().steps(vec!["CART".into(), "SHIP".into(), "PAY".into()]).on_change(move |i: &u32| said.set(format!("step {i}").into()))))
}

#[test]
fn checkout_stepper_overrides_copy() {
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
