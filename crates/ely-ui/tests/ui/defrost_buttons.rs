//! 1676 DefrostButtons: generated from compose; renders and answers its checks.

use ely_nsh_car::{defrost_buttons};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(defrost_buttons().on_change(move |e: &ely_nsh_car::DefrostButtonsEvent| { let ely_nsh_car::DefrostButtonsEvent::Change(i, on) = e; said.set(format!("key {i} {on}").into()) }))))
}

#[test]
fn defrost_buttons_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:REAR WINDOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:key 1 true").unwrap(), "missing {}; on screen: {:?}", "text:said:key 1 true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DF_AUTO_OFF".into(), "QV0S0".into()), ("DF_KEYS".into(), "QV1S0 | QV1S1 | QV1S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_car::copy::register();
    ely_nsh_base::copy::set("car", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(defrost_buttons().on_change(move |e: &ely_nsh_car::DefrostButtonsEvent| { let ely_nsh_car::DefrostButtonsEvent::Change(i, on) = e; said.set(format!("key {i} {on}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_car::copy::register(); ely_nsh_base::copy::set("car", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(defrost_buttons().on_change(move |e: &ely_nsh_car::DefrostButtonsEvent| { let ely_nsh_car::DefrostButtonsEvent::Change(i, on) = e; said.set(format!("key {i} {on}").into()) }))))
}

#[test]
fn defrost_buttons_overrides_copy() {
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
