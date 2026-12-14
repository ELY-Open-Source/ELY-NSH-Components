//! 2606 ToolNode: generated from compose; renders and answers its checks.

use ely_nsh_ai::{tool_node};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tool_node().tool("send_email").params(vec!["to".into()]).values(vec!["{{lead.email}}".into()]).state(1).on_test(move || said.set("test".into())))))
}

#[test]
fn tool_node_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:{{lead.email}}").unwrap(), "missing {}; on screen: {:?}", "text:{{lead.email}}", app.screen().texts());
    app.press("text:TEST TOOL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:test").unwrap(), "missing {}; on screen: {:?}", "text:said:test", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TN_KIND".into(), "QV0S0".into()), ("TN_PARAMS".into(), "QV1S0".into()), ("TN_STATES".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("TN_TEST".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tool_node().tool("send_email").params(vec!["to".into()]).values(vec!["{{lead.email}}".into()]).state(1).on_test(move || said.set("test".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tool_node().tool("send_email").params(vec!["to".into()]).values(vec!["{{lead.email}}".into()]).state(1).on_test(move || said.set("test".into())))))
}

#[test]
fn tool_node_overrides_copy() {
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
