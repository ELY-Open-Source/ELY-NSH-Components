//! 2518 HousingApplication: generated from compose; renders and answers its checks.

use ely_nsh_gov::{housing_application};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(housing_application().kinds(vec!["Public rental".into()]))))
}

#[test]
fn housing_application_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:HOUSEHOLD SIZE").unwrap(), "missing {}; on screen: {:?}", "text:HOUSEHOLD SIZE", app.screen().texts());
    app.press("text:SUBMIT APPLICATION").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Enter annual income").unwrap(), "missing {}; on screen: {:?}", "text:Enter annual income", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("HA_COLLAPSE".into(), "QV0S0 {name}".into()), ("HA_DECLARE".into(), "QV1S0".into()), ("HA_DECLARE_HINT".into(), "QV2S0".into()), ("HA_DECLARE_TITLE".into(), "QV3S0".into()), ("HA_EXPAND".into(), "QV4S0 {name}".into()), ("HA_HOUSEHOLD".into(), "QV5S0".into()), ("HA_HOUSING".into(), "QV6S0".into()), ("HA_INCOME".into(), "QV7S0".into()), ("HA_INCOME_HINT".into(), "QV8S0".into()), ("HA_KIND".into(), "QV9S0".into()), ("HA_MONEY".into(), "QV10S0".into()), ("HA_NEED_DECLARE".into(), "QV11S0".into()), ("HA_NEED_INCOME".into(), "QV12S0".into()), ("HA_SEND".into(), "QV13S0".into()), ("HA_SIZE".into(), "QV14S0".into()), ("HA_TITLE".into(), "QV15S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(housing_application().kinds(vec!["Public rental".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(housing_application().kinds(vec!["Public rental".into()]))))
}

#[test]
fn housing_application_overrides_copy() {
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
