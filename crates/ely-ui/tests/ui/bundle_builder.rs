//! 0675 BundleBuilder: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{bundle_builder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(bundle_builder().items(vec!["MUG".into(), "BOWL".into()]).count(2).price(30.0).currency("USD").on_add(move |v: &Vec<String>| said.set(format!("set {}", v.len()).into()))))
}

#[test]
fn bundle_builder_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MUG").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:BOWL").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:ADD BUNDLE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:set 2").unwrap(), "missing {}; on screen: {:?}", "text:said:set 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BB_ADD".into(), "QV0S0".into()), ("BB_IN".into(), "QV1S0".into()), ("BB_PICK".into(), "QV2S0".into()), ("BB_PRICE".into(), "QV3S0".into()), ("BB_TITLE".into(), "QV4S0 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(bundle_builder().items(vec!["MUG".into(), "BOWL".into()]).count(2).price(30.0).currency("USD").on_add(move |v: &Vec<String>| said.set(format!("set {}", v.len()).into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(bundle_builder().items(vec!["MUG".into(), "BOWL".into()]).count(2).price(30.0).currency("USD").on_add(move |v: &Vec<String>| said.set(format!("set {}", v.len()).into()))))
}

#[test]
fn bundle_builder_overrides_copy() {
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
