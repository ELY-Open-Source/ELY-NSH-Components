//! 1219 SchemaExplorer: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{schema_explorer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(schema_explorer().types(vec!["User".into(), "Order".into()]).owners(vec![0, 1]).fields(vec!["email".into(), "total".into()]).kinds(vec!["String".into(), "Float".into()]).notes(vec!["".into(), "".into()]))))
}

#[test]
fn schema_explorer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(!app.screen().matches("text:total").unwrap(), "still shows {}; on screen: {:?}", "text:total", app.screen().texts());
    app.press("text:ORDER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:total").unwrap(), "missing {}; on screen: {:?}", "text:total", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SX_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("SX_EMPTY".into(), "QV1S0".into()), ("SX_FIELDS".into(), "QV2S0 {n}".into()), ("SX_LABEL".into(), "QV3S0".into()), ("SX_NONE".into(), "QV4S0".into()), ("SX_SORT".into(), "QV5S0 {column}".into()), ("SX_TYPES".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(schema_explorer().types(vec!["User".into(), "Order".into()]).owners(vec![0, 1]).fields(vec!["email".into(), "total".into()]).kinds(vec!["String".into(), "Float".into()]).notes(vec!["".into(), "".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(schema_explorer().types(vec!["User".into(), "Order".into()]).owners(vec![0, 1]).fields(vec!["email".into(), "total".into()]).kinds(vec!["String".into(), "Float".into()]).notes(vec!["".into(), "".into()]))))
}

#[test]
fn schema_explorer_overrides_copy() {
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
