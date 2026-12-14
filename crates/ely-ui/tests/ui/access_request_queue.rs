//! 1091 AccessRequestQueue: generated from compose; renders and answers its checks.

use ely_nsh_saas::{access_request_queue};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(access_request_queue().people(vec!["Ana".into(), "Ben".into()]).resources(vec!["Billing".into(), "Analytics".into()]).reasons(vec!["Invoices".into(), "Q4 review".into()]).times(vec!["1h".into(), "2h".into()]).on_deny(move |i: &u32| said.set(format!("deny {i}").into())))))
}

#[test]
fn access_request_queue_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:BEN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Q4 review").unwrap(), "missing {}; on screen: {:?}", "text:Q4 review", app.screen().texts());
    app.press("text:DENY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:deny 1").unwrap(), "missing {}; on screen: {:?}", "text:said:deny 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AR_ANSWER".into(), "QV0S0".into()), ("AR_GRANT".into(), "QV1S0".into()), ("AR_KEYS".into(), "QV2S0 | QV2S1".into()), ("AR_LABEL".into(), "QV3S0".into()), ("AR_ROLES".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("AR_WORDS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 {n} | QV5S4".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(access_request_queue().people(vec!["Ana".into(), "Ben".into()]).resources(vec!["Billing".into(), "Analytics".into()]).reasons(vec!["Invoices".into(), "Q4 review".into()]).times(vec!["1h".into(), "2h".into()]).on_deny(move |i: &u32| said.set(format!("deny {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(access_request_queue().people(vec!["Ana".into(), "Ben".into()]).resources(vec!["Billing".into(), "Analytics".into()]).reasons(vec!["Invoices".into(), "Q4 review".into()]).times(vec!["1h".into(), "2h".into()]).on_deny(move |i: &u32| said.set(format!("deny {i}").into())))))
}

#[test]
fn access_request_queue_overrides_copy() {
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
