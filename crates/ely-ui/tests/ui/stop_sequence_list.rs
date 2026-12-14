//! 0780 StopSequenceList: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{stop_sequence_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stop_sequence_list().stops(vec!["STORGATA 4".into(), "TOLLBUGATA 9".into()])))
}

#[test]
fn stop_sequence_list_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:STORGATA 4").unwrap(), "missing {}; on screen: {:?}", "text:STORGATA 4", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SQ_ACTIONS".into(), "QV0S0 {name} | QV0S1 {name} | QV0S2 {name}".into()), ("SQ_ADD".into(), "QV1S0".into()), ("SQ_LIMIT".into(), "QV2S0".into()), ("SQ_NEXT".into(), "QV3S0".into()), ("SQ_SLOT".into(), "QV4S0 {n}".into()), ("SQ_TITLE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stop_sequence_list().stops(vec!["STORGATA 4".into(), "TOLLBUGATA 9".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stop_sequence_list().stops(vec!["STORGATA 4".into(), "TOLLBUGATA 9".into()])))
}

#[test]
fn stop_sequence_list_overrides_copy() {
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
