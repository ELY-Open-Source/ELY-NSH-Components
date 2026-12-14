//! 2562 ErrorRecovery: generated from compose; renders and answers its checks.

use ely_nsh_ai::{error_recovery};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(error_recovery().error("The site blocked the agent").code("HTTP 403").on_recover(move |i: &u32| said.set(format!("go {i}").into())))))
}

#[test]
fn error_recovery_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:HTTP 403").unwrap(), "missing {}; on screen: {:?}", "text:HTTP 403", app.screen().texts());
    app.press("text:ASK HUMAN OPERATOR").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:CONTINUE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:go 2").unwrap(), "missing {}; on screen: {:?}", "text:said:go 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ER_CHOICE".into(), "QV0S0".into()), ("ER_CHOICES".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("ER_GO".into(), "QV2S0".into()), ("ER_TITLE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(error_recovery().error("The site blocked the agent").code("HTTP 403").on_recover(move |i: &u32| said.set(format!("go {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(error_recovery().error("The site blocked the agent").code("HTTP 403").on_recover(move |i: &u32| said.set(format!("go {i}").into())))))
}

#[test]
fn error_recovery_overrides_copy() {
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
