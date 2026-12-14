//! 1342 NormalizeDialog: generated from compose; renders and answers its checks.

use ely_nsh_audio::{normalize_dialog};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(normalize_dialog().open(true).peak(-6.0).target(-1.0).on_apply(move |e: &ely_nsh_audio::NormalizeDialogEvent| { if let ely_nsh_audio::NormalizeDialogEvent::Apply(m, t) = e { said.set(format!("apply {m} {t}").into()) } })))
}

#[test]
fn normalize_dialog_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/\\+5.0/").unwrap(), "missing {}; on screen: {:?}", "text:/\\+5.0/", app.screen().texts());
    app.press("text:NORMALIZE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:apply 0 -1").unwrap(), "missing {}; on screen: {:?}", "text:said:apply 0 -1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ND_APPLY".into(), "QV0S0".into()), ("ND_CANCEL".into(), "QV1S0".into()), ("ND_GAIN".into(), "QV2S0 {n}".into()), ("ND_MODE".into(), "QV3S0".into()), ("ND_MODES".into(), "QV4S0 | QV4S1".into()), ("ND_MODE_HINTS".into(), "QV5S0 | QV5S1".into()), ("ND_TARGET".into(), "QV6S0".into()), ("ND_TARGET_VALUE".into(), "QV7S0 {value}".into()), ("ND_TITLE".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(normalize_dialog().open(true).peak(-6.0).target(-1.0).on_apply(move |e: &ely_nsh_audio::NormalizeDialogEvent| { if let ely_nsh_audio::NormalizeDialogEvent::Apply(m, t) = e { said.set(format!("apply {m} {t}").into()) } })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(normalize_dialog().open(true).peak(-6.0).target(-1.0).on_apply(move |e: &ely_nsh_audio::NormalizeDialogEvent| { if let ely_nsh_audio::NormalizeDialogEvent::Apply(m, t) = e { said.set(format!("apply {m} {t}").into()) } })))
}

#[test]
fn normalize_dialog_overrides_copy() {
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
