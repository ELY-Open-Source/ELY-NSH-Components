//! 2620 OutputSchemaView: generated from compose; renders and answers its checks.

use ely_nsh_ai::{output_schema_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(output_schema_view().schema("{\"type\": \"object\"}").example("{\"booked\": 2}"))))
}

#[test]
fn output_schema_view_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:EXAMPLE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/booked/").unwrap(), "missing {}; on screen: {:?}", "text:/booked/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("OS_COLLAPSE".into(), "QV0S0".into()), ("OS_COPIED".into(), "QV1S0".into()), ("OS_COPY".into(), "QV2S0".into()), ("OS_EXPAND".into(), "QV3S0".into()), ("OS_LAST".into(), "QV4S0".into()), ("OS_MATCH".into(), "QV5S0".into()), ("OS_MISMATCH".into(), "QV6S0".into()), ("OS_TITLE".into(), "QV7S0".into()), ("OS_VIEW".into(), "QV8S0".into()), ("OS_VIEWS".into(), "QV9S0 | QV9S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(output_schema_view().schema("{\"type\": \"object\"}").example("{\"booked\": 2}"))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(output_schema_view().schema("{\"type\": \"object\"}").example("{\"booked\": 2}"))))
}

#[test]
fn output_schema_view_overrides_copy() {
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
