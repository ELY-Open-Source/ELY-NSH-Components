//! 2603 WorkflowCanvas: generated from compose; renders and answers its checks.

use ely_nsh_ai::{workflow_canvas};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(workflow_canvas().kinds(vec!["Trigger".into(), "LLM".into()]).status(vec!["2".into(), "09:40".into(), "OK".into()]).on_run(move || said.set("run".into())))))
}

#[test]
fn workflow_canvas_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RUN WORKFLOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:run").unwrap(), "missing {}; on screen: {:?}", "text:said:run", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WC_BOARD".into(), "QV0S0".into()), ("WC_PORTS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("WC_RUN".into(), "QV2S0".into()), ("WC_STATUS".into(), "QV3S0".into()), ("WC_TERMS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("WC_WORDS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(workflow_canvas().kinds(vec!["Trigger".into(), "LLM".into()]).status(vec!["2".into(), "09:40".into(), "OK".into()]).on_run(move || said.set("run".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(workflow_canvas().kinds(vec!["Trigger".into(), "LLM".into()]).status(vec!["2".into(), "09:40".into(), "OK".into()]).on_run(move || said.set("run".into())))))
}

#[test]
fn workflow_canvas_overrides_copy() {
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
