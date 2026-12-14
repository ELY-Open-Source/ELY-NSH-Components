//! 0543 ChargebackCase: generated from compose; renders and answers its checks.

use ely_nsh_banking::{chargeback_case};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(chargeback_case().status("OPEN").events(vec!["FILED".into()]).times(vec!["APR 2".into()]).on_respond(move || said.set("respond".into())))))
}

#[test]
fn chargeback_case_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:OPEN").unwrap(), "missing {}; on screen: {:?}", "text:OPEN", app.screen().texts());
    app.press("text:SUBMIT RESPONSE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:respond").unwrap(), "missing {}; on screen: {:?}", "text:said:respond", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CH_DEADLINE".into(), "QV0S0".into()), ("CH_EVIDENCE".into(), "QV1S0".into()), ("CH_FILES".into(), "QV2S0 {name} | QV2S1 {name} | QV2S2 | QV2S3 | QV2S4 {n} | QV2S5 | QV2S6 | QV2S7 | QV2S8".into()), ("CH_HISTORY".into(), "QV3S0".into()), ("CH_LATE".into(), "QV4S0".into()), ("CH_NOW".into(), "QV5S0".into()), ("CH_RESPOND".into(), "QV6S0".into()), ("CH_TITLE".into(), "QV7S0".into()), ("CH_UNITS".into(), "QV8S0 | QV8S1 | QV8S2 | QV8S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(chargeback_case().status("OPEN").events(vec!["FILED".into()]).times(vec!["APR 2".into()]).on_respond(move || said.set("respond".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(chargeback_case().status("OPEN").events(vec!["FILED".into()]).times(vec!["APR 2".into()]).on_respond(move || said.set("respond".into())))))
}

#[test]
fn chargeback_case_overrides_copy() {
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
