//! 2593 RegressionAlert: generated from compose; renders and answers its checks.

use ely_nsh_ai::{regression_alert};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(regression_alert().suite("Refunds").drop("0.84 to 0.71").ticks(vec!["R-11".into(), "R-12".into()]).scores(vec![0.84, 0.71]).baseline(0.82).on_mute(move || said.set("mute".into())))))
}

#[test]
fn regression_alert_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:0.84 to 0.71").unwrap(), "missing {}; on screen: {:?}", "text:0.84 to 0.71", app.screen().texts());
    app.press("text:MUTE ALERT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mute").unwrap(), "missing {}; on screen: {:?}", "text:said:mute", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RA_CHART".into(), "QV0S0".into()), ("RA_MUTE".into(), "QV1S0".into()), ("RA_OPEN".into(), "QV2S0".into()), ("RA_SERIES".into(), "QV3S0 | QV3S1".into()), ("RA_TITLE".into(), "QV4S0 {suite}".into()), ("RA_UNIT".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(regression_alert().suite("Refunds").drop("0.84 to 0.71").ticks(vec!["R-11".into(), "R-12".into()]).scores(vec![0.84, 0.71]).baseline(0.82).on_mute(move || said.set("mute".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(regression_alert().suite("Refunds").drop("0.84 to 0.71").ticks(vec!["R-11".into(), "R-12".into()]).scores(vec![0.84, 0.71]).baseline(0.82).on_mute(move || said.set("mute".into())))))
}

#[test]
fn regression_alert_overrides_copy() {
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
