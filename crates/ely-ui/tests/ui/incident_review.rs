//! 2639 IncidentReview: generated from compose; renders and answers its checks.

use ely_nsh_ai::{incident_review};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(incident_review().title("Wrong refunds").severity("SEV-2").events(vec!["Alert fired".into()]).times(vec!["09:12".into()]).actions(vec!["Add refund eval".into()]))))
}

#[test]
fn incident_review_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/SEV-2/i").unwrap(), "missing {}; on screen: {:?}", "text:/SEV-2/i", app.screen().texts());
    assert!(app.screen().matches("text:/Add refund eval/i").unwrap(), "missing {}; on screen: {:?}", "text:/Add refund eval/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IR_ACTIONS".into(), "QV0S0".into()), ("IR_HINT".into(), "QV1S0".into()), ("IR_LESSONS".into(), "QV2S0".into()), ("IR_RESOLVED".into(), "QV3S0".into()), ("IR_TIMELINE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(incident_review().title("Wrong refunds").severity("SEV-2").events(vec!["Alert fired".into()]).times(vec!["09:12".into()]).actions(vec!["Add refund eval".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(incident_review().title("Wrong refunds").severity("SEV-2").events(vec!["Alert fired".into()]).times(vec!["09:12".into()]).actions(vec!["Add refund eval".into()]))))
}

#[test]
fn incident_review_overrides_copy() {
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
