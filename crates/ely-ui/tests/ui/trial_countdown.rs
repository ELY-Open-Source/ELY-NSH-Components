//! 1114 TrialCountdown: generated from compose; renders and answers its checks.

use ely_nsh_saas::{trial_countdown};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(trial_countdown().starts(0.0).ends(1.0).plan("Business").on_upgrade(move || said.set("upgrade".into()))))
}

#[test]
fn trial_countdown_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:EXPIRED").unwrap(), "missing {}; on screen: {:?}", "text:EXPIRED", app.screen().texts());
    app.press("text:UPGRADE NOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:upgrade").unwrap(), "missing {}; on screen: {:?}", "text:said:upgrade", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TC_BODY".into(), "QV0S0".into()), ("TC_FORMAT".into(), "QV1S0 {value}".into()), ("TC_LEFT".into(), "QV2S0".into()), ("TC_OVER".into(), "QV3S0".into()), ("TC_TITLE".into(), "QV4S0 {plan}".into()), ("TC_UNITS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("TC_UPGRADE".into(), "QV6S0".into()), ("TC_USED".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(trial_countdown().starts(0.0).ends(1.0).plan("Business").on_upgrade(move || said.set("upgrade".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(trial_countdown().starts(0.0).ends(1.0).plan("Business").on_upgrade(move || said.set("upgrade".into()))))
}

#[test]
fn trial_countdown_overrides_copy() {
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
