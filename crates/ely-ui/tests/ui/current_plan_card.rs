//! 1104 CurrentPlanCard: generated from compose; renders and answers its checks.

use ely_nsh_saas::{current_plan_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(current_plan_card().plan("Team").price("USD 120 / mo").renews("1 Jan").items(vec!["Seats".into()]).values(vec!["8 / 10".into()]).on_cancel(move || said.set("cancel".into()))))
}

#[test]
fn current_plan_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:8 / 10").unwrap(), "missing {}; on screen: {:?}", "text:8 / 10", app.screen().texts());
    app.press("text:CANCEL PLAN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:cancel").unwrap(), "missing {}; on screen: {:?}", "text:said:cancel", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CP_CANCEL".into(), "QV0S0".into()), ("CP_CHANGE".into(), "QV1S0".into()), ("CP_RENEWS".into(), "QV2S0 {date}".into()), ("CP_USAGE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(current_plan_card().plan("Team").price("USD 120 / mo").renews("1 Jan").items(vec!["Seats".into()]).values(vec!["8 / 10".into()]).on_cancel(move || said.set("cancel".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(current_plan_card().plan("Team").price("USD 120 / mo").renews("1 Jan").items(vec!["Seats".into()]).values(vec!["8 / 10".into()]).on_cancel(move || said.set("cancel".into()))))
}

#[test]
fn current_plan_card_overrides_copy() {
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
