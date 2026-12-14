//! 0738 LabelPrintQueue: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{label_print_queue};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(label_print_queue().printer("ZEBRA 2").connected(true).rows(vec![vec!["SHIP-1Z9".into(), "1".into(), "QUEUED".into()]]).on_reprint(move |i: &u32| said.set(format!("reprint {i}").into()))))
}

#[test]
fn label_print_queue_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SHIP-1Z9").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:REPRINT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:reprint 0").unwrap(), "missing {}; on screen: {:?}", "text:said:reprint 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LQ_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("LQ_EMPTY".into(), "QV1S0".into()), ("LQ_JOBS".into(), "QV2S0".into()), ("LQ_OFFLINE".into(), "QV3S0".into()), ("LQ_ONLINE".into(), "QV4S0".into()), ("LQ_PAUSE".into(), "QV5S0".into()), ("LQ_PAUSED".into(), "QV6S0".into()), ("LQ_REPRINT".into(), "QV7S0".into()), ("LQ_RUNNING".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(label_print_queue().printer("ZEBRA 2").connected(true).rows(vec![vec!["SHIP-1Z9".into(), "1".into(), "QUEUED".into()]]).on_reprint(move |i: &u32| said.set(format!("reprint {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(label_print_queue().printer("ZEBRA 2").connected(true).rows(vec![vec!["SHIP-1Z9".into(), "1".into(), "QUEUED".into()]]).on_reprint(move |i: &u32| said.set(format!("reprint {i}").into()))))
}

#[test]
fn label_print_queue_overrides_copy() {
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
