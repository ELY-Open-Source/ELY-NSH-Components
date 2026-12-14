//! 0871 DischargeSummary: generated from compose; renders and answers its checks.

use ely_nsh_medical::{discharge_summary};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(discharge_summary().medicines(vec!["Metoprolol".into()]).instructions(vec!["No driving for 48 h".into()]).on_print(move || said.set("print".into()))))
}

#[test]
fn discharge_summary_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NO DRIVING FOR 48 H").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:PRINT SUMMARY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:print").unwrap(), "missing {}; on screen: {:?}", "text:said:print", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DH_MEDICINES".into(), "QV0S0".into()), ("DH_NO_MEDICINES".into(), "QV1S0".into()), ("DH_PRINT".into(), "QV2S0".into()), ("DH_STAY".into(), "QV3S0".into()), ("DH_TERMS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("DH_TITLE".into(), "QV5S0".into()), ("DH_UNDERSTOOD".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(discharge_summary().medicines(vec!["Metoprolol".into()]).instructions(vec!["No driving for 48 h".into()]).on_print(move || said.set("print".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(discharge_summary().medicines(vec!["Metoprolol".into()]).instructions(vec!["No driving for 48 h".into()]).on_print(move || said.set("print".into()))))
}

#[test]
fn discharge_summary_overrides_copy() {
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
