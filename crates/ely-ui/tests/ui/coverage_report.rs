//! 1186 CoverageReport: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{coverage_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(coverage_report().files(vec!["src".into(), "lib.rs".into()]).depths(vec![0, 1]).lines(vec![200.0, 200.0]).covered(vec![150.0, 150.0]).base(70.0).on_open(move |i: &u32| said.set(format!("file {i}").into())))))
}

#[test]
fn coverage_report_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:75.0%").unwrap(), "missing {}; on screen: {:?}", "text:75.0%", app.screen().texts());
    app.press("text:LIB.RS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:file 1").unwrap(), "missing {}; on screen: {:?}", "text:said:file 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CA_CHANGE".into(), "QV0S0".into()), ("CA_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("CA_DOWN".into(), "QV2S0 {delta}".into()), ("CA_LABEL".into(), "QV3S0".into()), ("CA_MARKS".into(), "QV4S0 | QV4S1".into()), ("CA_PERIOD".into(), "QV5S0".into()), ("CA_TOTAL".into(), "QV6S0".into()), ("CA_UNIT".into(), "QV7S0".into()), ("CA_UP".into(), "QV8S0 {delta}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(coverage_report().files(vec!["src".into(), "lib.rs".into()]).depths(vec![0, 1]).lines(vec![200.0, 200.0]).covered(vec![150.0, 150.0]).base(70.0).on_open(move |i: &u32| said.set(format!("file {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(coverage_report().files(vec!["src".into(), "lib.rs".into()]).depths(vec![0, 1]).lines(vec![200.0, 200.0]).covered(vec![150.0, 150.0]).base(70.0).on_open(move |i: &u32| said.set(format!("file {i}").into())))))
}

#[test]
fn coverage_report_overrides_copy() {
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
