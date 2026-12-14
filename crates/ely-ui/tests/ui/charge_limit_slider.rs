//! 1692 ChargeLimitSlider: generated from compose; renders and answers its checks.

use ely_nsh_car::{charge_limit_slider};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(charge_limit_slider().limit(80.0).charge(0.5))))
}

#[test]
fn charge_limit_slider_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Recommended for daily driving.").unwrap(), "missing {}; on screen: {:?}", "text:Recommended for daily driving.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CM_DAILY".into(), "QV0S0".into()), ("CM_LABEL".into(), "QV1S0".into()), ("CM_NOW".into(), "QV2S0".into()), ("CM_NOW_READ".into(), "QV3S0 {value}".into()), ("CM_PERCENT".into(), "QV4S0 {value}".into()), ("CM_TRIP".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_car::copy::register();
    ely_nsh_base::copy::set("car", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(charge_limit_slider().limit(80.0).charge(0.5))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_car::copy::register(); ely_nsh_base::copy::set("car", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(charge_limit_slider().limit(80.0).charge(0.5))))
}

#[test]
fn charge_limit_slider_overrides_copy() {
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
