//! 0942 SpacedRepetition: generated from compose; renders and answers its checks.

use ely_nsh_education::{spaced_repetition};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(spaced_repetition().counts(vec!["12".into(), "4".into(), "31".into()]).on_start(move || said.set("start".into()))))
}

#[test]
fn spaced_repetition_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:31").unwrap(), "missing {}; on screen: {:?}", "text:31", app.screen().texts());
    app.press("text:START REVIEW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:start").unwrap(), "missing {}; on screen: {:?}", "text:said:start", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SR_COUNTS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("SR_DAYS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4 | QV1S5 | QV1S6".into()), ("SR_HISTORY".into(), "QV2S0".into()), ("SR_LEGEND".into(), "QV3S0 | QV3S1".into()), ("SR_START".into(), "QV4S0".into()), ("SR_TODAY".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(spaced_repetition().counts(vec!["12".into(), "4".into(), "31".into()]).on_start(move || said.set("start".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(spaced_repetition().counts(vec!["12".into(), "4".into(), "31".into()]).on_start(move || said.set("start".into()))))
}

#[test]
fn spaced_repetition_overrides_copy() {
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
