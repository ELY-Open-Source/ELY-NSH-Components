//! 0939 NoteTaking: generated from compose; renders and answers its checks.

use ely_nsh_education::{note_taking};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(note_taking().lesson("Pivot tables").value("Rows become groups.").on_save(move |v: &String| said.set(format!("save {v}").into()))))
}

#[test]
fn note_taking_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE NOTE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save Rows become groups.").unwrap(), "missing {}; on screen: {:?}", "text:said:save Rows become groups.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("NT_ADD".into(), "QV0S0".into()), ("NT_LABEL".into(), "QV1S0".into()), ("NT_MODES".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 {n}".into()), ("NT_ON".into(), "QV3S0".into()), ("NT_REMOVE".into(), "QV4S0 {tag}".into()), ("NT_SAVE".into(), "QV5S0".into()), ("NT_TAGS".into(), "QV6S0".into()), ("NT_TAG_HINT".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(note_taking().lesson("Pivot tables").value("Rows become groups.").on_save(move |v: &String| said.set(format!("save {v}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(note_taking().lesson("Pivot tables").value("Rows become groups.").on_save(move |v: &String| said.set(format!("save {v}").into()))))
}

#[test]
fn note_taking_overrides_copy() {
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
