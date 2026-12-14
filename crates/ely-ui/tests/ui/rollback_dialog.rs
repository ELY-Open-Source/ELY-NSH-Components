//! 1190 RollbackDialog: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{rollback_dialog};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(rollback_dialog().current("v3").versions(vec!["v2".into(), "v1".into()]).dates(vec!["1d".into(), "3d".into()]).on_rollback(move |i: &u32| said.set(format!("back {i}").into())))))
}

#[test]
fn rollback_dialog_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ROLL BACK").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:v1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:HOLD TO ROLL BACK").unwrap(), "missing {}; on screen: {:?}", "text:HOLD TO ROLL BACK", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RB_HOLD".into(), "QV0S0".into()), ("RB_LIVE".into(), "QV1S0 {version}".into()), ("RB_OPEN".into(), "QV2S0".into()), ("RB_PICK".into(), "QV3S0".into()), ("RB_TITLE".into(), "QV4S0".into()), ("RB_WARN".into(), "QV5S0".into()), ("RB_WARN_BODY".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(rollback_dialog().current("v3").versions(vec!["v2".into(), "v1".into()]).dates(vec!["1d".into(), "3d".into()]).on_rollback(move |i: &u32| said.set(format!("back {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(rollback_dialog().current("v3").versions(vec!["v2".into(), "v1".into()]).dates(vec!["1d".into(), "3d".into()]).on_rollback(move |i: &u32| said.set(format!("back {i}").into())))))
}

#[test]
fn rollback_dialog_overrides_copy() {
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
