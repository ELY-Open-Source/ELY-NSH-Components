//! 0986 MistakeBook: generated from compose; renders and answers its checks.

use ely_nsh_education::{mistake_book};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(mistake_book().questions(vec!["7 × 8?".into(), "Past of go?".into()]).subjects(vec!["Maths".into(), "English".into()]).answers(vec!["56".into(), "went".into()]).on_retry(move |i: &u32| said.set(format!("retry {i}").into()))))
}

#[test]
fn mistake_book_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PAST OF GO?").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:went").unwrap(), "missing {}; on screen: {:?}", "text:went", app.screen().texts());
    app.press("text:RETRY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:retry 1").unwrap(), "missing {}; on screen: {:?}", "text:said:retry 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MB_ANSWER".into(), "QV0S0".into()), ("MB_EMPTY".into(), "QV1S0".into()), ("MB_LABEL".into(), "QV2S0".into()), ("MB_LEARNED".into(), "QV3S0".into()), ("MB_RETRY".into(), "QV4S0".into()), ("MB_RIGHT".into(), "QV5S0".into()), ("MB_SUBJECTS".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(mistake_book().questions(vec!["7 × 8?".into(), "Past of go?".into()]).subjects(vec!["Maths".into(), "English".into()]).answers(vec!["56".into(), "went".into()]).on_retry(move |i: &u32| said.set(format!("retry {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(mistake_book().questions(vec!["7 × 8?".into(), "Past of go?".into()]).subjects(vec!["Maths".into(), "English".into()]).answers(vec!["56".into(), "went".into()]).on_retry(move |i: &u32| said.set(format!("retry {i}").into()))))
}

#[test]
fn mistake_book_overrides_copy() {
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
