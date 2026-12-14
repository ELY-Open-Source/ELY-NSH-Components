//! 2612 RunInspector: generated from compose; renders and answers its checks.

use ely_nsh_ai::{run_inspector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(run_inspector().nodes(vec!["Trigger".into(), "LLM".into()]).times(vec!["0.1 s".into(), "1.4 s".into()]).outputs(vec!["{}".into(), "{\"text\": \"Booked\"}".into()]).total("1.5 s"))))
}

#[test]
fn run_inspector_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^LLM$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/Booked/").unwrap(), "missing {}; on screen: {:?}", "text:/Booked/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RI_COLLAPSE".into(), "QV0S0".into()), ("RI_COPIED".into(), "QV1S0".into()), ("RI_COPY".into(), "QV2S0".into()), ("RI_EXPAND".into(), "QV3S0".into()), ("RI_OUTPUT".into(), "QV4S0".into()), ("RI_PICKED".into(), "QV5S0".into()), ("RI_TITLE".into(), "QV6S0".into()), ("RI_TOTAL".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(run_inspector().nodes(vec!["Trigger".into(), "LLM".into()]).times(vec!["0.1 s".into(), "1.4 s".into()]).outputs(vec!["{}".into(), "{\"text\": \"Booked\"}".into()]).total("1.5 s"))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(run_inspector().nodes(vec!["Trigger".into(), "LLM".into()]).times(vec!["0.1 s".into(), "1.4 s".into()]).outputs(vec!["{}".into(), "{\"text\": \"Booked\"}".into()]).total("1.5 s"))))
}

#[test]
fn run_inspector_overrides_copy() {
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
