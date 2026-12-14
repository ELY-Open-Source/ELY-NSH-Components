//! 0471 SupportTicketForm: generated from compose; renders and answers its checks.

use ely_nsh_finance::{support_ticket_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(support_ticket_form()))
}

#[test]
fn support_ticket_form_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Subject").unwrap(), "missing {}; on screen: {:?}", "label:Subject", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TK_BODY".into(), "QV0S0".into()), ("TK_BODY_HINT".into(), "QV1S0".into()), ("TK_FILES".into(), "QV2S0".into()), ("TK_FILE_LABELS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 {name} | QV3S4 {name} {limit} | QV3S5 {n} | QV3S6 | QV3S7 | QV3S8 | QV3S9".into()), ("TK_MISSING".into(), "QV4S0".into()), ("TK_PICK".into(), "QV5S0".into()), ("TK_SEND".into(), "QV6S0".into()), ("TK_SUBJECT".into(), "QV7S0".into()), ("TK_SUBJECT_HINT".into(), "QV8S0".into()), ("TK_TITLE".into(), "QV9S0".into()), ("TK_TOPIC".into(), "QV10S0".into()), ("TK_TOPICS".into(), "QV11S0 | QV11S1 | QV11S2 | QV11S3 | QV11S4 | QV11S5".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(support_ticket_form()))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(support_ticket_form()))
}

#[test]
fn support_ticket_form_overrides_copy() {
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
