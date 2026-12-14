//! 2608 LoopNode: generated from compose; renders and answers its checks.

use ely_nsh_ai::{loop_node};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(loop_node().lists(vec!["leads".into()]).max(50.0).pass(3).total(12))))
}

#[test]
fn loop_node_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/3/").unwrap(), "missing {}; on screen: {:?}", "text:/3/", app.screen().texts());
    assert!(app.screen().matches("label:/Loop progress/i").unwrap(), "missing {}; on screen: {:?}", "label:/Loop progress/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LO_CHECKED".into(), "QV0S0 {item}".into()), ("LO_DONE".into(), "QV1S0".into()), ("LO_LIST".into(), "QV2S0".into()), ("LO_MAX".into(), "QV3S0".into()), ("LO_MAX_HINT".into(), "QV4S0".into()), ("LO_PASS".into(), "QV5S0 {n} {total}".into()), ("LO_PERCENT".into(), "QV6S0 {value}".into()), ("LO_TITLE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(loop_node().lists(vec!["leads".into()]).max(50.0).pass(3).total(12))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(loop_node().lists(vec!["leads".into()]).max(50.0).pass(3).total(12))))
}

#[test]
fn loop_node_overrides_copy() {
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
