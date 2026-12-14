//! 2524 CitizenSurvey: generated from compose; renders and answers its checks.

use ely_nsh_gov::{citizen_survey};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(citizen_survey().questions(vec!["How clean are the streets?".into()]).options(vec![vec!["Clean".into(), "Dirty".into()]]).on_submit(move |v: &Vec<u32>| said.set(format!("sent {}", v.len()).into())))))
}

#[test]
fn citizen_survey_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^How clean are the streets.$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^How clean are the streets.$/i", app.screen().texts());
    app.press("text:/^Dirty$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SUBMIT SURVEY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sent 1").unwrap(), "missing {}; on screen: {:?}", "text:said:sent 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CZ_BACK".into(), "QV0S0".into()), ("CZ_COMPLETE".into(), "QV1S0".into()), ("CZ_CURRENT".into(), "QV2S0".into()), ("CZ_NEXT".into(), "QV3S0".into()), ("CZ_PROGRESS".into(), "QV4S0 {n} {total}".into()), ("CZ_SEND".into(), "QV5S0".into()), ("CZ_STEP".into(), "QV6S0 {n} {total} {name} {state}".into()), ("CZ_UPCOMING".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(citizen_survey().questions(vec!["How clean are the streets?".into()]).options(vec![vec!["Clean".into(), "Dirty".into()]]).on_submit(move |v: &Vec<u32>| said.set(format!("sent {}", v.len()).into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(citizen_survey().questions(vec!["How clean are the streets?".into()]).options(vec![vec!["Clean".into(), "Dirty".into()]]).on_submit(move |v: &Vec<u32>| said.set(format!("sent {}", v.len()).into())))))
}

#[test]
fn citizen_survey_overrides_copy() {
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
