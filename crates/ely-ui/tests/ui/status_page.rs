//! 1150 StatusPage: generated from compose; renders and answers its checks.

use ely_nsh_saas::{status_page};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(status_page().parts(vec!["API".into(), "Web".into()]).states(vec![0, 1]).days(vec!["1".into()]).uptime(vec![vec![100.0], vec![98.0]]).incidents(vec!["Slow web".into()]).times(vec!["1 Dec".into()]).on_incident(move |i: &u32| said.set(format!("inc {i}").into())))))
}

#[test]
fn status_page_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SOME DEGRADED").unwrap(), "missing {}; on screen: {:?}", "text:SOME DEGRADED", app.screen().texts());
    app.press("text:/slow web/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:inc 0").unwrap(), "missing {}; on screen: {:?}", "text:said:inc 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SP_BODY".into(), "QV0S0".into()), ("SP_HISTORY".into(), "QV1S0".into()), ("SP_LEGEND".into(), "QV2S0 | QV2S1".into()), ("SP_NOW".into(), "QV3S0".into()), ("SP_OVERALL".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("SP_STATES".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("SP_UPTIME".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(status_page().parts(vec!["API".into(), "Web".into()]).states(vec![0, 1]).days(vec!["1".into()]).uptime(vec![vec![100.0], vec![98.0]]).incidents(vec!["Slow web".into()]).times(vec!["1 Dec".into()]).on_incident(move |i: &u32| said.set(format!("inc {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(status_page().parts(vec!["API".into(), "Web".into()]).states(vec![0, 1]).days(vec!["1".into()]).uptime(vec![vec![100.0], vec![98.0]]).incidents(vec!["Slow web".into()]).times(vec!["1 Dec".into()]).on_incident(move |i: &u32| said.set(format!("inc {i}").into())))))
}

#[test]
fn status_page_overrides_copy() {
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
