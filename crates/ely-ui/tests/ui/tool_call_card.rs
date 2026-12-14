//! 2547 ToolCallCard: generated from compose; renders and answers its checks.

use ely_nsh_ai::{tool_call_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tool_call_card().tool("search_web").args("{\"q\": \"fares\"}").state(1).duration("0.8 s").on_rerun(move || said.set("rerun".into())))))
}

#[test]
fn tool_call_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/search_web/i").unwrap(), "missing {}; on screen: {:?}", "text:/search_web/i", app.screen().texts());
    app.press("text:RERUN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:rerun").unwrap(), "missing {}; on screen: {:?}", "text:said:rerun", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TC_ARGS".into(), "QV0S0".into()), ("TC_COLLAPSE".into(), "QV1S0".into()), ("TC_COPIED".into(), "QV2S0".into()), ("TC_COPY".into(), "QV3S0".into()), ("TC_EXPAND".into(), "QV4S0".into()), ("TC_RERUN".into(), "QV5S0".into()), ("TC_STATES".into(), "QV6S0 | QV6S1 | QV6S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tool_call_card().tool("search_web").args("{\"q\": \"fares\"}").state(1).duration("0.8 s").on_rerun(move || said.set("rerun".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tool_call_card().tool("search_web").args("{\"q\": \"fares\"}").state(1).duration("0.8 s").on_rerun(move || said.set("rerun".into())))))
}

#[test]
fn tool_call_card_overrides_copy() {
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
