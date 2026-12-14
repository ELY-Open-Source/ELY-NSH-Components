//! 0726 PutawayTask: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{putaway_task};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(putaway_task().sku("LAMP-OAK").quantity(12).from("DOCK 2").bin("A-01-03")))
}

#[test]
fn putaway_task_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:LAMP-OAK").unwrap(), "missing {}; on screen: {:?}", "text:LAMP-OAK", app.screen().texts());
    assert!(app.screen().matches("text:A-01-03").unwrap(), "missing {}; on screen: {:?}", "text:A-01-03", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PW_BIN".into(), "QV0S0".into()), ("PW_DONE".into(), "QV1S0".into()), ("PW_MOVE".into(), "QV2S0 {n} {from}".into()), ("PW_SCAN".into(), "QV3S0".into()), ("PW_SCAN_HINT".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(putaway_task().sku("LAMP-OAK").quantity(12).from("DOCK 2").bin("A-01-03")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(putaway_task().sku("LAMP-OAK").quantity(12).from("DOCK 2").bin("A-01-03")))
}

#[test]
fn putaway_task_overrides_copy() {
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
