//! 0935 LessonOutline: generated from compose; renders and answers its checks.

use ely_nsh_education::{lesson_outline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(lesson_outline().lessons(vec!["Intro".into(), "Tables".into()]).lengths(vec!["Video · 6 min".into(), "Video · 9 min".into()]).current(1)))
}

#[test]
fn lesson_outline_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Video · 9 min").unwrap(), "missing {}; on screen: {:?}", "text:Video · 9 min", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LO_DONE".into(), "QV0S0 {step}".into()), ("LO_FORMAT".into(), "QV1S0 {value}".into()), ("LO_LABEL".into(), "QV2S0".into()), ("LO_RING".into(), "QV3S0".into()), ("LO_STEP".into(), "QV4S0 {n} {total} {step}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(lesson_outline().lessons(vec!["Intro".into(), "Tables".into()]).lengths(vec!["Video · 6 min".into(), "Video · 9 min".into()]).current(1)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(lesson_outline().lessons(vec!["Intro".into(), "Tables".into()]).lengths(vec!["Video · 6 min".into(), "Video · 9 min".into()]).current(1)))
}

#[test]
fn lesson_outline_overrides_copy() {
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
