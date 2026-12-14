//! 0797 EndOfDaySummary: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{end_of_day_summary};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(end_of_day_summary().values(vec!["38".into(), "4".into(), "112 KM".into(), "8.5 H".into()]).returns(vec!["1Z999AA1".into()])))
}

#[test]
fn end_of_day_summary_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:112 KM").unwrap(), "missing {}; on screen: {:?}", "text:112 KM", app.screen().texts());
    assert!(app.screen().matches("text:1Z999AA1").unwrap(), "missing {}; on screen: {:?}", "text:1Z999AA1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ED_END".into(), "QV0S0".into()), ("ED_NAMES".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("ED_NONE".into(), "QV2S0".into()), ("ED_OUTCOMES".into(), "QV3S0".into()), ("ED_READINGS".into(), "QV4S0".into()), ("ED_RETURNS".into(), "QV5S0".into()), ("ED_SLICES".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into()), ("ED_TITLE".into(), "QV7S0".into()), ("ED_TOTAL".into(), "QV8S0".into()), ("ED_UNIT".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(end_of_day_summary().values(vec!["38".into(), "4".into(), "112 KM".into(), "8.5 H".into()]).returns(vec!["1Z999AA1".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(end_of_day_summary().values(vec!["38".into(), "4".into(), "112 KM".into(), "8.5 H".into()]).returns(vec!["1Z999AA1".into()])))
}

#[test]
fn end_of_day_summary_overrides_copy() {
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
