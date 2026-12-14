//! 0941 FlashcardDeck: generated from compose; renders and answers its checks.

use ely_nsh_education::{flashcard_deck};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(flashcard_deck().fronts(vec!["Median".into(), "Mode".into()]).backs(vec!["The middle value".into(), "The most common value".into()]).on_grade(move |g: &u32| said.set(format!("grade {g}").into()))))
}

#[test]
fn flashcard_deck_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FLIP CARD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:The middle value").unwrap(), "missing {}; on screen: {:?}", "text:The middle value", app.screen().texts());
    app.press("text:GOOD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:grade 2").unwrap(), "missing {}; on screen: {:?}", "text:said:grade 2", app.screen().texts());
    assert!(app.screen().matches("text:Mode").unwrap(), "missing {}; on screen: {:?}", "text:Mode", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FD_ANSWER".into(), "QV0S0".into()), ("FD_DOT".into(), "QV1S0 {n} {total}".into()), ("FD_DOTS".into(), "QV2S0".into()), ("FD_GRADES".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("FD_GRADES_LABEL".into(), "QV4S0".into()), ("FD_PLACE".into(), "QV5S0 {n} {total}".into()), ("FD_PROMPT".into(), "QV6S0".into()), ("FD_TURN".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(flashcard_deck().fronts(vec!["Median".into(), "Mode".into()]).backs(vec!["The middle value".into(), "The most common value".into()]).on_grade(move |g: &u32| said.set(format!("grade {g}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(flashcard_deck().fronts(vec!["Median".into(), "Mode".into()]).backs(vec!["The middle value".into(), "The most common value".into()]).on_grade(move |g: &u32| said.set(format!("grade {g}").into()))))
}

#[test]
fn flashcard_deck_overrides_copy() {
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
