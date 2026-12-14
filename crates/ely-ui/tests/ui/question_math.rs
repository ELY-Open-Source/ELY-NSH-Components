//! 0977 QuestionMath: generated from compose; renders and answers its checks.

use ely_nsh_education::{question_math};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(question_math().problem("Area of a 3 by 4 rectangle").answer(12.0).unit("cm²")))
}

#[test]
fn question_math_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:AREA OF A 3 BY 4 RECTANGLE").unwrap(), "missing {}; on screen: {:?}", "text:AREA OF A 3 BY 4 RECTANGLE", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("QX_CHECK".into(), "QV0S0".into()), ("QX_FORMULA".into(), "QV1S0".into()), ("QX_FUNCTIONS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4 | QV2S5".into()), ("QX_FUNCTION_NOTES".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4 | QV3S5".into()), ("QX_HINT".into(), "QV4S0".into()), ("QX_RESULT".into(), "QV5S0".into()), ("QX_RIGHT".into(), "QV6S0".into()), ("QX_VALUE".into(), "QV7S0".into()), ("QX_WAITING".into(), "QV8S0".into()), ("QX_WORDS".into(), "QV9S0 | QV9S1".into()), ("QX_WRONG".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(question_math().problem("Area of a 3 by 4 rectangle").answer(12.0).unit("cm²")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(question_math().problem("Area of a 3 by 4 rectangle").answer(12.0).unit("cm²")))
}

#[test]
fn question_math_overrides_copy() {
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
