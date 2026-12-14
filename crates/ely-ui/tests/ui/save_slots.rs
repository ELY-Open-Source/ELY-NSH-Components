//! 2093 SaveSlots: generated from compose; renders and answers its checks.

use ely_nsh_game::{save_slots};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(save_slots().shots(vec!["a.png".into(), "".into()]).places(vec!["Dock".into()]).on_new(move |i: &u32| said.set(format!("new {i}").into())))))
}

#[test]
fn save_slots_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NEW SAVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:new 1").unwrap(), "missing {}; on screen: {:?}", "text:said:new 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SS_ANNOUNCE".into(), "QV0S0 {label}".into()), ("SS_DELETE".into(), "QV1S0".into()), ("SS_EMPTY".into(), "QV2S0".into()), ("SS_GONE".into(), "QV3S0".into()), ("SS_LOAD".into(), "QV4S0".into()), ("SS_NEW".into(), "QV5S0".into()), ("SS_NO".into(), "QV6S0".into()), ("SS_SAVED".into(), "QV7S0 {time}".into()), ("SS_SLOT".into(), "QV8S0 {n}".into()), ("SS_SURE".into(), "QV9S0".into()), ("SS_TITLE".into(), "QV10S0".into()), ("SS_YES".into(), "QV11S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(save_slots().shots(vec!["a.png".into(), "".into()]).places(vec!["Dock".into()]).on_new(move |i: &u32| said.set(format!("new {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(save_slots().shots(vec!["a.png".into(), "".into()]).places(vec!["Dock".into()]).on_new(move |i: &u32| said.set(format!("new {i}").into())))))
}

#[test]
fn save_slots_overrides_copy() {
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
