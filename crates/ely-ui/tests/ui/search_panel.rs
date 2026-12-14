//! 1259 SearchPanel: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{search_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(search_panel().query("Todo").files(vec!["a.rs".into()]).owners(vec![0, 0]).lines(vec!["// todo: fix".into(), "let x = 1;".into()]).numbers(vec![3, 4]).on_open(move |i: &u32| said.set(format!("hit {i}").into())))))
}

#[test]
fn search_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:OPEN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:hit 0").unwrap(), "missing {}; on screen: {:?}", "text:said:hit 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SE_CASE".into(), "QV0S0".into()), ("SE_CLEAR".into(), "QV1S0".into()), ("SE_COUNT".into(), "QV2S0 {n} {files}".into()), ("SE_FIND".into(), "QV3S0".into()), ("SE_FIND_HINT".into(), "QV4S0".into()), ("SE_OPEN".into(), "QV5S0".into()), ("SE_OPTIONS".into(), "QV6S0".into()), ("SE_WHERE".into(), "QV7S0 {file} {line}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(search_panel().query("Todo").files(vec!["a.rs".into()]).owners(vec![0, 0]).lines(vec!["// todo: fix".into(), "let x = 1;".into()]).numbers(vec![3, 4]).on_open(move |i: &u32| said.set(format!("hit {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(search_panel().query("Todo").files(vec!["a.rs".into()]).owners(vec![0, 0]).lines(vec!["// todo: fix".into(), "let x = 1;".into()]).numbers(vec![3, 4]).on_open(move |i: &u32| said.set(format!("hit {i}").into())))))
}

#[test]
fn search_panel_overrides_copy() {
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
