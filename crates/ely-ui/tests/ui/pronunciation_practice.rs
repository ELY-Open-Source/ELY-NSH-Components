//! 0944 PronunciationPractice: generated from compose; renders and answers its checks.

use ely_nsh_education::{pronunciation_practice};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pronunciation_practice().phrase("Bonjour, ça va ?").sound("/bɔ̃ʒuʁ sa va/").peaks(vec![0.2, 0.6, 0.4]).score(0.8)))
}

#[test]
fn pronunciation_practice_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Bonjour, ça va ?").unwrap(), "missing {}; on screen: {:?}", "text:Bonjour, ça va ?", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PP_READOUT".into(), "QV0S0 {value}".into()), ("PP_RECORD".into(), "QV1S0".into()), ("PP_SCORE".into(), "QV2S0".into()), ("PP_TAKE".into(), "QV3S0".into()), ("PP_WAVE".into(), "QV4S0 {time} | QV4S1 {start} {end} | QV4S2 | QV4S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pronunciation_practice().phrase("Bonjour, ça va ?").sound("/bɔ̃ʒuʁ sa va/").peaks(vec![0.2, 0.6, 0.4]).score(0.8)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pronunciation_practice().phrase("Bonjour, ça va ?").sound("/bɔ̃ʒuʁ sa va/").peaks(vec![0.2, 0.6, 0.4]).score(0.8)))
}

#[test]
fn pronunciation_practice_overrides_copy() {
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
