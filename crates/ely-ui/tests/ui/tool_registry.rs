//! 2565 ToolRegistry: generated from compose; renders and answers its checks.

use ely_nsh_ai::{tool_registry};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tool_registry().tools(vec!["search_web".into(), "read_file".into()]).sources(vec!["Built in".into(), "MCP".into()]).calls(vec!["1,204".into(), "88".into()]).states(vec!["On".into(), "Off".into()]).on_add(move || said.set("add".into())))))
}

#[test]
fn tool_registry_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1,204").unwrap(), "missing {}; on screen: {:?}", "text:1,204", app.screen().texts());
    app.press("text:REGISTER TOOL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add").unwrap(), "missing {}; on screen: {:?}", "text:said:add", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TR_ADD".into(), "QV0S0".into()), ("TR_CLEAR".into(), "QV1S0".into()), ("TR_COLUMNS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("TR_EMPTY".into(), "QV3S0".into()), ("TR_HINT".into(), "QV4S0".into()), ("TR_SEARCH".into(), "QV5S0".into()), ("TR_SORT".into(), "QV6S0 {column}".into()), ("TR_TITLE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tool_registry().tools(vec!["search_web".into(), "read_file".into()]).sources(vec!["Built in".into(), "MCP".into()]).calls(vec!["1,204".into(), "88".into()]).states(vec!["On".into(), "Off".into()]).on_add(move || said.set("add".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tool_registry().tools(vec!["search_web".into(), "read_file".into()]).sources(vec!["Built in".into(), "MCP".into()]).calls(vec!["1,204".into(), "88".into()]).states(vec!["On".into(), "Off".into()]).on_add(move || said.set("add".into())))))
}

#[test]
fn tool_registry_overrides_copy() {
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
