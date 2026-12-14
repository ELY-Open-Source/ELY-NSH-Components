//! 1263 BreakpointList: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{breakpoint_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(breakpoint_list().places(vec!["a.rs:4".into(), "b.rs:9".into()]).conditions(vec!["".into(), "".into()]).enabled(vec!["a.rs:4".into()]).on_change(move |v: &Vec<String>| said.set(format!("on {}", v.join(",")).into())))))
}

#[test]
fn breakpoint_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:b.rs:9").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:on a.rs:4,b.rs:9").unwrap(), "missing {}; on screen: {:?}", "text:said:on a.rs:4,b.rs:9", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BP_ASK".into(), "QV0S0".into()), ("BP_CLEAR".into(), "QV1S0".into()), ("BP_DONE".into(), "QV2S0".into()), ("BP_LABEL".into(), "QV3S0".into()), ("BP_NO".into(), "QV4S0".into()), ("BP_OFF".into(), "QV5S0".into()), ("BP_ON".into(), "QV6S0".into()), ("BP_THROWN".into(), "QV7S0".into()), ("BP_THROWN_HINT".into(), "QV8S0".into()), ("BP_WHEN".into(), "QV9S0 {place} {condition}".into()), ("BP_YES".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(breakpoint_list().places(vec!["a.rs:4".into(), "b.rs:9".into()]).conditions(vec!["".into(), "".into()]).enabled(vec!["a.rs:4".into()]).on_change(move |v: &Vec<String>| said.set(format!("on {}", v.join(",")).into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(breakpoint_list().places(vec!["a.rs:4".into(), "b.rs:9".into()]).conditions(vec!["".into(), "".into()]).enabled(vec!["a.rs:4".into()]).on_change(move |v: &Vec<String>| said.set(format!("on {}", v.join(",")).into())))))
}

#[test]
fn breakpoint_list_overrides_copy() {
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
