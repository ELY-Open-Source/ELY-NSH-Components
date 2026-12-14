//! 1227 ErDiagram: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{er_diagram};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(er_diagram().tables(vec!["users".into(), "orders".into()]).columns(vec!["id".into(), "user_id".into()]).owners(vec![0, 1]).types(vec!["int".into(), "int".into()]).relations(vec!["orders.user_id → users.id".into()]).on_table(move |i: &u32| said.set(format!("t {i}").into())))))
}

#[test]
fn er_diagram_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:INSPECT >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:t 1").unwrap(), "missing {}; on screen: {:?}", "text:said:t 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ER_COLUMNS".into(), "QV0S0 {n}".into()), ("ER_KEYS".into(), "QV1S0".into()), ("ER_NO_KEYS".into(), "QV2S0".into()), ("ER_OPEN".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(er_diagram().tables(vec!["users".into(), "orders".into()]).columns(vec!["id".into(), "user_id".into()]).owners(vec![0, 1]).types(vec!["int".into(), "int".into()]).relations(vec!["orders.user_id → users.id".into()]).on_table(move |i: &u32| said.set(format!("t {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(er_diagram().tables(vec!["users".into(), "orders".into()]).columns(vec!["id".into(), "user_id".into()]).owners(vec![0, 1]).types(vec!["int".into(), "int".into()]).relations(vec!["orders.user_id → users.id".into()]).on_table(move |i: &u32| said.set(format!("t {i}").into())))))
}

#[test]
fn er_diagram_overrides_copy() {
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
