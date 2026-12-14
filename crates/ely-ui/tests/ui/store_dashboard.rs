//! 0684 StoreDashboard: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{store_dashboard};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(store_dashboard().values(vec!["$4,210".into()]).alerts(vec!["3 LOW STOCK".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn store_dashboard_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:3 LOW STOCK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DB_ALERTS".into(), "QV0S0".into()), ("DB_CLEAR".into(), "QV1S0".into()), ("DB_READINGS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("DB_SALES".into(), "QV3S0".into()), ("DB_SERIES".into(), "QV4S0".into()), ("DB_TITLE".into(), "QV5S0".into()), ("DB_TODAY".into(), "QV6S0".into()), ("DB_UNIT".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(store_dashboard().values(vec!["$4,210".into()]).alerts(vec!["3 LOW STOCK".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(store_dashboard().values(vec!["$4,210".into()]).alerts(vec!["3 LOW STOCK".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn store_dashboard_overrides_copy() {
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
