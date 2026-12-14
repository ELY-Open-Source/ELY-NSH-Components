//! 0646 OrderList: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{order_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(order_list().rows(vec![vec!["NS-1".into(), "APR 2".into(), "$49".into(), "IN TRANSIT".into()], vec!["NS-2".into(), "APR 4".into(), "$9".into(), "REFUNDED".into()]]).states(vec![2, 3]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn order_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RETURNED").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:NS-1").unwrap(), "still shows {}; on screen: {:?}", "text:NS-1", app.screen().texts());
    app.press("text:NS-2").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("OL_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("OL_EMPTY".into(), "QV1S0".into()), ("OL_LABEL".into(), "QV2S0".into()), ("OL_TABS".into(), "QV3S0".into()), ("OL_TAB_NAMES".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(order_list().rows(vec![vec!["NS-1".into(), "APR 2".into(), "$49".into(), "IN TRANSIT".into()], vec!["NS-2".into(), "APR 4".into(), "$9".into(), "REFUNDED".into()]]).states(vec![2, 3]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(order_list().rows(vec![vec!["NS-1".into(), "APR 2".into(), "$49".into(), "IN TRANSIT".into()], vec!["NS-2".into(), "APR 4".into(), "$9".into(), "REFUNDED".into()]]).states(vec![2, 3]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn order_list_overrides_copy() {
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
