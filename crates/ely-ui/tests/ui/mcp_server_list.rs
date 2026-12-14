//! 2567 McpServerList: generated from compose; renders and answers its checks.

use ely_nsh_ai::{mcp_server_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mcp_server_list().servers(vec!["github".into()]).urls(vec!["stdio".into()]).states(vec![0]).enabled(vec![0]).on_add(move || said.set("add".into())))))
}

#[test]
fn mcp_server_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:stdio").unwrap(), "missing {}; on screen: {:?}", "text:stdio", app.screen().texts());
    app.press("text:ADD SERVER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add").unwrap(), "missing {}; on screen: {:?}", "text:said:add", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MC_ADD".into(), "QV0S0".into()), ("MC_OFF".into(), "QV1S0".into()), ("MC_ON".into(), "QV2S0".into()), ("MC_STATES".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("MC_TITLE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mcp_server_list().servers(vec!["github".into()]).urls(vec!["stdio".into()]).states(vec![0]).enabled(vec![0]).on_add(move || said.set("add".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mcp_server_list().servers(vec!["github".into()]).urls(vec!["stdio".into()]).states(vec![0]).enabled(vec![0]).on_add(move || said.set("add".into())))))
}

#[test]
fn mcp_server_list_overrides_copy() {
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
