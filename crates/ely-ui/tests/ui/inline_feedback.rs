//! 0996 InlineFeedback: generated from compose; renders and answers its checks.

use ely_nsh_education::{inline_feedback};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(inline_feedback().before(vec!["Their going home.".into()]).after(vec!["They are going home.".into()]).authors(vec!["Ms Lund".into()]).notes(vec!["Check their / they are.".into()]).times(vec!["10:04".into()])))
}

#[test]
fn inline_feedback_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Check their / they are.").unwrap(), "missing {}; on screen: {:?}", "text:Check their / they are.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IF_COMMENT".into(), "QV0S0".into()), ("IF_COMPOSER".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 {n} {max} | QV1S4".into()), ("IF_COUNTS".into(), "QV2S0 {n} | QV2S1 {n}".into()), ("IF_LABEL".into(), "QV3S0".into()), ("IF_MODES".into(), "QV4S0 | QV4S1".into()), ("IF_NOTES".into(), "QV5S0".into()), ("IF_PLACEHOLDER".into(), "QV6S0".into()), ("IF_THREAD".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3 | QV7S4 | QV7S5 {n}".into()), ("IF_TITLES".into(), "QV8S0 | QV8S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(inline_feedback().before(vec!["Their going home.".into()]).after(vec!["They are going home.".into()]).authors(vec!["Ms Lund".into()]).notes(vec!["Check their / they are.".into()]).times(vec!["10:04".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(inline_feedback().before(vec!["Their going home.".into()]).after(vec!["They are going home.".into()]).authors(vec!["Ms Lund".into()]).notes(vec!["Check their / they are.".into()]).times(vec!["10:04".into()])))
}

#[test]
fn inline_feedback_overrides_copy() {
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
