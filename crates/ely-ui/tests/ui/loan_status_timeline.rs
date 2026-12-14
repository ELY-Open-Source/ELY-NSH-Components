//! 0561 LoanStatusTimeline: generated from compose; renders and answers its checks.

use ely_nsh_banking::{loan_status_timeline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(loan_status_timeline().value(2).officer("MAYA ROSS").times(vec!["APR 1".into()]))))
}

#[test]
fn loan_status_timeline_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:APR 1").unwrap(), "missing {}; on screen: {:?}", "text:APR 1", app.screen().texts());
    assert!(app.screen().matches("text:MAYA ROSS").unwrap(), "missing {}; on screen: {:?}", "text:MAYA ROSS", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LT_CARD_WORDS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4".into()), ("LT_NOW".into(), "QV1S0".into()), ("LT_OFFICER".into(), "QV2S0".into()), ("LT_STAGES".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4".into()), ("LT_STAGE_HINTS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4".into()), ("LT_TITLE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(loan_status_timeline().value(2).officer("MAYA ROSS").times(vec!["APR 1".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(loan_status_timeline().value(2).officer("MAYA ROSS").times(vec!["APR 1".into()]))))
}

#[test]
fn loan_status_timeline_overrides_copy() {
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
