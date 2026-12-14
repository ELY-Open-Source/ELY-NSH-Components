//! 2490 DispatchQueue: generated from compose; renders and answers its checks.

use ely_nsh_gov::{dispatch_queue};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(dispatch_queue().calls(vec![vec!["P2".into(), "Theft".into(), "8 Quay St".into(), "4 min".into()], vec!["P1".into(), "Assault".into(), "1 Elm Rd".into(), "1 min".into()]]).on_take(move |i: &u32| said.set(format!("take {i}").into())))))
}

#[test]
fn dispatch_queue_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Assault$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Assault$/i", app.screen().texts());
    app.press("text:/^Assault$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:take 1").unwrap(), "missing {}; on screen: {:?}", "text:said:take 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DQ_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("DQ_COLUMN_SORT".into(), "QV1S0 {column}".into()), ("DQ_DOWN".into(), "QV2S0".into()), ("DQ_KEYS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("DQ_NONE".into(), "QV4S0".into()), ("DQ_SORT".into(), "QV5S0".into()), ("DQ_TABLE".into(), "QV6S0".into()), ("DQ_TRIGGER".into(), "QV7S0 {name} {field}".into()), ("DQ_UP".into(), "QV8S0".into()), ("DQ_WAITING".into(), "QV9S0".into()), ("DQ_WAITING_SAY".into(), "QV10S0 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(dispatch_queue().calls(vec![vec!["P2".into(), "Theft".into(), "8 Quay St".into(), "4 min".into()], vec!["P1".into(), "Assault".into(), "1 Elm Rd".into(), "1 min".into()]]).on_take(move |i: &u32| said.set(format!("take {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(dispatch_queue().calls(vec![vec!["P2".into(), "Theft".into(), "8 Quay St".into(), "4 min".into()], vec!["P1".into(), "Assault".into(), "1 Elm Rd".into(), "1 min".into()]]).on_take(move |i: &u32| said.set(format!("take {i}").into())))))
}

#[test]
fn dispatch_queue_overrides_copy() {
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
