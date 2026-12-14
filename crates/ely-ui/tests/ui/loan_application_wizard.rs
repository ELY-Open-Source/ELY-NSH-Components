//! 0553 LoanApplicationWizard: generated from compose; renders and answers its checks.

use ely_nsh_banking::{loan_application_wizard};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(loan_application_wizard())))
}

#[test]
fn loan_application_wizard_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:LOAN PURPOSE").unwrap(), "missing {}; on screen: {:?}", "text:LOAN PURPOSE", app.screen().texts());
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:REQUESTED AMOUNT").unwrap(), "missing {}; on screen: {:?}", "text:REQUESTED AMOUNT", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LA_AMOUNT".into(), "QV0S0".into()), ("LA_BACK".into(), "QV1S0".into()), ("LA_CONSENT".into(), "QV2S0".into()), ("LA_CONSENT_HINT".into(), "QV3S0".into()), ("LA_INCOME".into(), "QV4S0".into()), ("LA_NEXT".into(), "QV5S0".into()), ("LA_PURPOSE".into(), "QV6S0".into()), ("LA_PURPOSES".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3".into()), ("LA_PURPOSE_HINTS".into(), "QV8S0 | QV8S1 | QV8S2 | QV8S3".into()), ("LA_REVIEW".into(), "QV9S0".into()), ("LA_REVIEW_NAMES".into(), "QV10S0 | QV10S1 | QV10S2 | QV10S3 | QV10S4".into()), ("LA_STEP".into(), "QV11S0 {n} {total} {name}".into()), ("LA_STEPS".into(), "QV12S0 | QV12S1 | QV12S2".into()), ("LA_SUBMIT".into(), "QV13S0".into()), ("LA_TERM".into(), "QV14S0".into()), ("LA_TERMS".into(), "QV15S0 | QV15S1 | QV15S2 | QV15S3".into()), ("LA_WORK".into(), "QV16S0".into()), ("LA_WORKS".into(), "QV17S0 | QV17S1 | QV17S2 | QV17S3 | QV17S4".into()), ("LA_WORK_PICK".into(), "QV18S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(loan_application_wizard())))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(loan_application_wizard())))
}

#[test]
fn loan_application_wizard_overrides_copy() {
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
