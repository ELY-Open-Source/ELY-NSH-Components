//! 0859 SoapNoteEditor: generated from compose; renders and answers its checks.

use ely_nsh_medical::{soap_note_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(soap_note_editor().patient("LIE, INGRID")))
}

#[test]
fn soap_note_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SUBJECTIVE >> nth=1").unwrap(), "missing {}; on screen: {:?}", "text:SUBJECTIVE >> nth=1", app.screen().texts());
    app.press("text:PLAN >> nth=0").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:PLAN >> nth=1").unwrap(), "missing {}; on screen: {:?}", "text:PLAN >> nth=1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SN_COUNT".into(), "QV0S0 {n}".into()), ("SN_NAV".into(), "QV1S0".into()), ("SN_PROMPTS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("SN_SECTIONS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("SN_SIGN".into(), "QV4S0".into()), ("SN_TITLE".into(), "QV5S0".into()), ("SN_TOOLS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5 | QV6S6 | QV6S7 | QV6S8 | QV6S9".into()), ("SN_TOOL_NAMES".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3 | QV7S4 | QV7S5 | QV7S6 | QV7S7 | QV7S8 | QV7S9".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(soap_note_editor().patient("LIE, INGRID")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(soap_note_editor().patient("LIE, INGRID")))
}

#[test]
fn soap_note_editor_overrides_copy() {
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
