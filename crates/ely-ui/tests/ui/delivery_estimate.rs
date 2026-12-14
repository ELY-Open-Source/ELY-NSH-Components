//! 0596 DeliveryEstimate: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{delivery_estimate};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(delivery_estimate().code("98101").methods(vec!["STANDARD".into(), "EXPRESS".into()]).windows(vec!["APR 14".into(), "APR 11".into()]).on_check(move |c: &String| said.set(format!("check {c}").into()))))
}

#[test]
fn delivery_estimate_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CHECK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:check 98101").unwrap(), "missing {}; on screen: {:?}", "text:said:check 98101", app.screen().texts());
    assert!(app.screen().matches("text:APR 14").unwrap(), "missing {}; on screen: {:?}", "text:APR 14", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DE_CHECK".into(), "QV0S0".into()), ("DE_CODE".into(), "QV1S0".into()), ("DE_HINT".into(), "QV2S0".into()), ("DE_PLACEHOLDER".into(), "QV3S0".into()), ("DE_TITLE".into(), "QV4S0".into()), ("DE_TO".into(), "QV5S0 {code}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(delivery_estimate().code("98101").methods(vec!["STANDARD".into(), "EXPRESS".into()]).windows(vec!["APR 14".into(), "APR 11".into()]).on_check(move |c: &String| said.set(format!("check {c}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(delivery_estimate().code("98101").methods(vec!["STANDARD".into(), "EXPRESS".into()]).windows(vec!["APR 14".into(), "APR 11".into()]).on_check(move |c: &String| said.set(format!("check {c}").into()))))
}

#[test]
fn delivery_estimate_overrides_copy() {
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
