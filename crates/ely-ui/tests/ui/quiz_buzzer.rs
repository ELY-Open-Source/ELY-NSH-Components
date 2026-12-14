//! 0954 QuizBuzzer: generated from compose; renders and answers its checks.

use ely_nsh_education::{quiz_buzzer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(quiz_buzzer().question("Capital of Peru?").names(vec!["Lina".into()]).times(vec!["1.2 s".into()]).on_buzz(move || said.set("buzz".into()))))
}

#[test]
fn quiz_buzzer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:BUZZ IN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:buzz").unwrap(), "missing {}; on screen: {:?}", "text:said:buzz", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("QB_BUZZ".into(), "QV0S0".into()), ("QB_ORDER".into(), "QV1S0".into()), ("QB_PLACE".into(), "QV2S0".into()), ("QB_ROUND".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(quiz_buzzer().question("Capital of Peru?").names(vec!["Lina".into()]).times(vec!["1.2 s".into()]).on_buzz(move || said.set("buzz".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(quiz_buzzer().question("Capital of Peru?").names(vec!["Lina".into()]).times(vec!["1.2 s".into()]).on_buzz(move || said.set("buzz".into()))))
}

#[test]
fn quiz_buzzer_overrides_copy() {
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
