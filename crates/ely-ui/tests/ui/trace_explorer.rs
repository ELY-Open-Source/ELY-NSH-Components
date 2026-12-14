//! 2635 TraceExplorer: generated from compose; renders and answers its checks.

use ely_nsh_ai::{trace_explorer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trace_explorer().spans(vec!["agent.run".into(), "llm.call".into()]).starts(vec![1, 2]).durations(vec![40, 12]).attributes(vec!["{}".into(), "{\"model\": \"Atlas\"}".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn trace_explorer_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/llm\\.call/i").unwrap(), "missing {}; on screen: {:?}", "text:/llm\\.call/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TE_ATTRS".into(), "QV0S0".into()), ("TE_BAR".into(), "QV1S0 {task} {start} {end}".into()), ("TE_COLLAPSE".into(), "QV2S0".into()), ("TE_COPIED".into(), "QV3S0".into()), ("TE_COPY".into(), "QV4S0".into()), ("TE_EXPAND".into(), "QV5S0".into()), ("TE_MARKS".into(), "QV6S0 | QV6S1 {n}".into()), ("TE_TITLE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trace_explorer().spans(vec!["agent.run".into(), "llm.call".into()]).starts(vec![1, 2]).durations(vec![40, 12]).attributes(vec!["{}".into(), "{\"model\": \"Atlas\"}".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trace_explorer().spans(vec!["agent.run".into(), "llm.call".into()]).starts(vec![1, 2]).durations(vec![40, 12]).attributes(vec!["{}".into(), "{\"model\": \"Atlas\"}".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn trace_explorer_overrides_copy() {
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
