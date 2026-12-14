//! 0455 KillSwitchPanel: generated from compose; renders and answers its checks.

use ely_nsh_finance::{kill_switch_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(kill_switch_panel().halted(true).working(3).on_resume(move || said.set("resume".into()))))
}

#[test]
fn kill_switch_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Desk status Halted").unwrap(), "missing {}; on screen: {:?}", "label:Desk status Halted", app.screen().texts());
    app.press("text:RESUME TRADING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:resume").unwrap(), "missing {}; on screen: {:?}", "text:said:resume", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("KS_ACTIVE".into(), "QV0S0".into()), ("KS_CANCEL".into(), "QV1S0".into()), ("KS_HALT".into(), "QV2S0".into()), ("KS_HALTED".into(), "QV3S0".into()), ("KS_NO".into(), "QV4S0".into()), ("KS_RESUME".into(), "QV5S0".into()), ("KS_STATE".into(), "QV6S0".into()), ("KS_TITLE".into(), "QV7S0".into()), ("KS_WORKING".into(), "QV8S0 {n}".into()), ("KS_YES".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(kill_switch_panel().halted(true).working(3).on_resume(move || said.set("resume".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(kill_switch_panel().halted(true).working(3).on_resume(move || said.set("resume".into()))))
}

#[test]
fn kill_switch_panel_overrides_copy() {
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
