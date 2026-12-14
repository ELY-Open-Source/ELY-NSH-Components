//! 0613 SortDropdown: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{SortDropdownEvent, sort_dropdown};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sort_dropdown().orders(vec!["PRICE".into(), "NEWEST".into()]).on_change(move |e: &SortDropdownEvent| { let SortDropdownEvent::Change(i, u) = e; said.set(format!("sort {i} {u}").into()) })))
}

#[test]
fn sort_dropdown_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Sort descending").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sort 0 true").unwrap(), "missing {}; on screen: {:?}", "text:said:sort 0 true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SD_CHECKED".into(), "QV0S0 {item}".into()), ("SD_DOWN".into(), "QV1S0".into()), ("SD_LABEL".into(), "QV2S0".into()), ("SD_TRIGGER".into(), "QV3S0".into()), ("SD_UP".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sort_dropdown().orders(vec!["PRICE".into(), "NEWEST".into()]).on_change(move |e: &SortDropdownEvent| { let SortDropdownEvent::Change(i, u) = e; said.set(format!("sort {i} {u}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sort_dropdown().orders(vec!["PRICE".into(), "NEWEST".into()]).on_change(move |e: &SortDropdownEvent| { let SortDropdownEvent::Change(i, u) = e; said.set(format!("sort {i} {u}").into()) })))
}

#[test]
fn sort_dropdown_overrides_copy() {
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
