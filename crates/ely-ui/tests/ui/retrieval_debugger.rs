//! 2572 RetrievalDebugger: generated from compose; renders and answers its checks.

use ely_nsh_ai::{retrieval_debugger};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(retrieval_debugger().query("refund window").chunks(vec!["Refunds take 5 days".into()]).scores(vec![0.82]).threshold(0.5))))
}

#[test]
fn retrieval_debugger_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:0.82").unwrap(), "missing {}; on screen: {:?}", "text:0.82", app.screen().texts());
    assert!(app.screen().matches("text:Refunds take 5 days").unwrap(), "missing {}; on screen: {:?}", "text:Refunds take 5 days", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RD_CLEAR".into(), "QV0S0".into()), ("RD_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("RD_CUT".into(), "QV2S0".into()), ("RD_DROPPED".into(), "QV3S0".into()), ("RD_EMPTY".into(), "QV4S0".into()), ("RD_FORMAT".into(), "QV5S0 {value}".into()), ("RD_HINT".into(), "QV6S0".into()), ("RD_KEPT".into(), "QV7S0".into()), ("RD_QUERY".into(), "QV8S0".into()), ("RD_RANK".into(), "QV9S0 {n}".into()), ("RD_SCORES".into(), "QV10S0".into()), ("RD_SERIES".into(), "QV11S0 | QV11S1".into()), ("RD_SORT".into(), "QV12S0 {column}".into()), ("RD_TABLE".into(), "QV13S0".into()), ("RD_UNIT".into(), "QV14S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(retrieval_debugger().query("refund window").chunks(vec!["Refunds take 5 days".into()]).scores(vec![0.82]).threshold(0.5))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(retrieval_debugger().query("refund window").chunks(vec!["Refunds take 5 days".into()]).scores(vec![0.82]).threshold(0.5))))
}

#[test]
fn retrieval_debugger_overrides_copy() {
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
