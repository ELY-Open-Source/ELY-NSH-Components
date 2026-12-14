//! 0872 SurgeryScheduleBoard: generated from compose; renders and answers its checks.

use ely_nsh_medical::{surgery_schedule_board};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(surgery_schedule_board().theatres(vec!["OR 1".into(), "OR 2".into()]).cases(vec![vec!["0".into(), "8".into(), "2".into(), "Hip replacement".into()], vec!["1".into(), "9".into(), "1".into(), "Appendectomy".into()]])))
}

#[test]
fn surgery_schedule_board_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:HIP REPLACEMENT").unwrap(), "missing {}; on screen: {:?}", "text:HIP REPLACEMENT", app.screen().texts());
    app.press("text:OR 2").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:APPENDECTOMY").unwrap(), "missing {}; on screen: {:?}", "text:APPENDECTOMY", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SB_BAR".into(), "QV0S0 {task} {start} {end}".into()), ("SB_LABEL".into(), "QV1S0".into()), ("SB_MARKS".into(), "QV2S0 | QV2S1 {n}".into()), ("SB_THEATRE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(surgery_schedule_board().theatres(vec!["OR 1".into(), "OR 2".into()]).cases(vec![vec!["0".into(), "8".into(), "2".into(), "Hip replacement".into()], vec!["1".into(), "9".into(), "1".into(), "Appendectomy".into()]])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(surgery_schedule_board().theatres(vec!["OR 1".into(), "OR 2".into()]).cases(vec![vec!["0".into(), "8".into(), "2".into(), "Hip replacement".into()], vec!["1".into(), "9".into(), "1".into(), "Appendectomy".into()]])))
}

#[test]
fn surgery_schedule_board_overrides_copy() {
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
