//! 0614 CategoryNav: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{category_nav};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(category_nav().names(vec!["HOME".into(), "LAMPS".into(), "DESK".into()]).parents(vec![0, 1, 2]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn category_nav_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:HOME").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:LAMPS").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:DESK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 2").unwrap(), "missing {}; on screen: {:?}", "text:said:open 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CN_ALL".into(), "QV0S0".into()), ("CN_EMPTY".into(), "QV1S0".into()), ("CN_EXPAND".into(), "QV2S0".into()), ("CN_LEAF".into(), "QV3S0".into()), ("CN_LIST".into(), "QV4S0".into()), ("CN_MORE".into(), "QV5S0 {n}".into()), ("CN_PATH".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(category_nav().names(vec!["HOME".into(), "LAMPS".into(), "DESK".into()]).parents(vec![0, 1, 2]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(category_nav().names(vec!["HOME".into(), "LAMPS".into(), "DESK".into()]).parents(vec![0, 1, 2]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn category_nav_overrides_copy() {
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
