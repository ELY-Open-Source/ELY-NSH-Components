//! 1202 SpanDetail: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{span_detail};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(span_detail().name("db.query").id("ab12").status(1).facts(vec!["pg".into(), "SELECT".into(), "5 ms".into(), "20 ms".into()]).attributes("{\"rows\": 3}"))))
}

#[test]
fn span_detail_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ERROR").unwrap(), "missing {}; on screen: {:?}", "text:ERROR", app.screen().texts());
    assert!(app.screen().matches("text:SELECT").unwrap(), "missing {}; on screen: {:?}", "text:SELECT", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SP_ABOUT".into(), "QV0S0".into()), ("SP_ATTRS".into(), "QV1S0".into()), ("SP_COLLAPSE".into(), "QV2S0".into()), ("SP_COPIED".into(), "QV3S0".into()), ("SP_COPY".into(), "QV4S0".into()), ("SP_COPY_ID".into(), "QV5S0".into()), ("SP_EXPAND".into(), "QV6S0".into()), ("SP_STATUS".into(), "QV7S0 | QV7S1".into()), ("SP_TERMS".into(), "QV8S0 | QV8S1 | QV8S2 | QV8S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(span_detail().name("db.query").id("ab12").status(1).facts(vec!["pg".into(), "SELECT".into(), "5 ms".into(), "20 ms".into()]).attributes("{\"rows\": 3}"))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(span_detail().name("db.query").id("ab12").status(1).facts(vec!["pg".into(), "SELECT".into(), "5 ms".into(), "20 ms".into()]).attributes("{\"rows\": 3}"))))
}

#[test]
fn span_detail_overrides_copy() {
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
