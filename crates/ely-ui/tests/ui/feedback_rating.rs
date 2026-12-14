//! 2428 FeedbackRating: generated from compose; renders and answers its checks.

use ely_nsh_gov::{feedback_rating};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(feedback_rating().service("Passport renewal"))))
}

#[test]
fn feedback_rating_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Passport renewal$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Passport renewal$/i", app.screen().texts());
    assert!(app.screen().matches("text:OVERALL RATING").unwrap(), "missing {}; on screen: {:?}", "text:OVERALL RATING", app.screen().texts());
    app.press("text:FAST").unwrap();
    assert!(app.settle(), "the app never settled");
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FR_FORMAT".into(), "QV0S0 {n} {total}".into()), ("FR_GOOD".into(), "QV1S0".into()), ("FR_NOTE".into(), "QV2S0".into()), ("FR_NOTE_HINT".into(), "QV3S0".into()), ("FR_SCORE".into(), "QV4S0".into()), ("FR_SEND".into(), "QV5S0".into()), ("FR_STEP".into(), "QV6S0 {n} {total}".into()), ("FR_TAGS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3".into()), ("FR_TITLE".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(feedback_rating().service("Passport renewal"))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(feedback_rating().service("Passport renewal"))))
}

#[test]
fn feedback_rating_overrides_copy() {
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
