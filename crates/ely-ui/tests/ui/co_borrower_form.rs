//! 0568 CoBorrowerForm: generated from compose; renders and answers its checks.

use ely_nsh_banking::{co_borrower_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(co_borrower_form()))
}

#[test]
fn co_borrower_form_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:RELATIONSHIP").unwrap(), "missing {}; on screen: {:?}", "text:RELATIONSHIP", app.screen().texts());
    assert!(app.screen().matches("text:EMAIL ADDRESS").unwrap(), "missing {}; on screen: {:?}", "text:EMAIL ADDRESS", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CW_ADD".into(), "QV0S0".into()), ("CW_CONSENT".into(), "QV1S0".into()), ("CW_CONSENT_HINT".into(), "QV2S0".into()), ("CW_EMAIL".into(), "QV3S0".into()), ("CW_INCOME".into(), "QV4S0".into()), ("CW_MISSING".into(), "QV5S0".into()), ("CW_NAME".into(), "QV6S0".into()), ("CW_NEED_CONSENT".into(), "QV7S0".into()), ("CW_RELATION".into(), "QV8S0".into()), ("CW_RELATIONS".into(), "QV9S0 | QV9S1 | QV9S2 | QV9S3 | QV9S4".into()), ("CW_RELATION_PICK".into(), "QV10S0".into()), ("CW_TITLE".into(), "QV11S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(co_borrower_form()))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(co_borrower_form()))
}

#[test]
fn co_borrower_form_overrides_copy() {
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
