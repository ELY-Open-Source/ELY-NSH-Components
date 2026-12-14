//! 2619 TestInputPanel: generated from compose; renders and answers its checks.

use ely_nsh_ai::{test_input_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(test_input_panel().input("{\"city\": \"Lisbon\"}").output("{\"ok\": true}").on_run(move |v: &String| said.set(format!("run {}", v.len()).into())))))
}

#[test]
fn test_input_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RUN TEST").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:run 18").unwrap(), "missing {}; on screen: {:?}", "text:said:run 18", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TX_BUSY".into(), "QV0S0".into()), ("TX_COLLAPSE".into(), "QV1S0".into()), ("TX_COPIED".into(), "QV2S0".into()), ("TX_COPY".into(), "QV3S0".into()), ("TX_EXPAND".into(), "QV4S0".into()), ("TX_FILE".into(), "QV5S0".into()), ("TX_INPUT".into(), "QV6S0".into()), ("TX_OUTPUT".into(), "QV7S0".into()), ("TX_READY".into(), "QV8S0".into()), ("TX_RUN".into(), "QV9S0".into()), ("TX_STATE".into(), "QV10S0".into()), ("TX_WORDS".into(), "QV11S0 {line} {col} | QV11S1 | QV11S2 | QV11S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(test_input_panel().input("{\"city\": \"Lisbon\"}").output("{\"ok\": true}").on_run(move |v: &String| said.set(format!("run {}", v.len()).into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(test_input_panel().input("{\"city\": \"Lisbon\"}").output("{\"ok\": true}").on_run(move |v: &String| said.set(format!("run {}", v.len()).into())))))
}

#[test]
fn test_input_panel_overrides_copy() {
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
