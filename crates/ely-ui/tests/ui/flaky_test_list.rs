//! 1185 FlakyTestList: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{flaky_test_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(flaky_test_list().tests(vec!["login".into(), "upload".into()]).rates(vec![12.0, 4.0]).lasts(vec!["1h".into(), "2d".into()]).on_quarantine(move |i: &u32| said.set(format!("q {i}").into())))))
}

#[test]
fn flaky_test_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:UPLOAD").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:/^QUARANTINE/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:QUARANTINE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:q 1").unwrap(), "missing {}; on screen: {:?}", "text:said:q 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FL_ASK".into(), "QV0S0".into()), ("FL_CHART".into(), "QV1S0".into()), ("FL_DONE".into(), "QV2S0".into()), ("FL_LABEL".into(), "QV3S0".into()), ("FL_LINE".into(), "QV4S0 {rate} {last}".into()), ("FL_NO".into(), "QV5S0".into()), ("FL_NONE".into(), "QV6S0".into()), ("FL_QUARANTINE".into(), "QV7S0 {name}".into()), ("FL_RATE".into(), "QV8S0".into()), ("FL_UNIT".into(), "QV9S0".into()), ("FL_YES".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(flaky_test_list().tests(vec!["login".into(), "upload".into()]).rates(vec![12.0, 4.0]).lasts(vec!["1h".into(), "2d".into()]).on_quarantine(move |i: &u32| said.set(format!("q {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(flaky_test_list().tests(vec!["login".into(), "upload".into()]).rates(vec![12.0, 4.0]).lasts(vec!["1h".into(), "2d".into()]).on_quarantine(move |i: &u32| said.set(format!("q {i}").into())))))
}

#[test]
fn flaky_test_list_overrides_copy() {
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
