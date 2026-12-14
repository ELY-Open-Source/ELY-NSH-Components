//! 1804 PriceAlertTravel: generated from compose; renders and answers its checks.

use ely_nsh_travel::{price_alert_travel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(price_alert_travel().route("LHR to LIS").on_alert(move |v: &bool| said.set(format!("alert {v}").into())))))
}

#[test]
fn price_alert_travel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Price drop alert/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:alert true").unwrap(), "missing {}; on screen: {:?}", "text:said:alert true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PL_ALERT".into(), "QV0S0".into()), ("PL_ALERT_HINT".into(), "QV1S0".into()), ("PL_OFF".into(), "QV2S0".into()), ("PL_ON".into(), "QV3S0".into()), ("PL_PERIOD".into(), "QV4S0".into()), ("PL_TARGET".into(), "QV5S0".into()), ("PL_TARGET_READ".into(), "QV6S0 {value}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_travel::copy::register();
    ely_nsh_base::copy::set("travel", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(price_alert_travel().route("LHR to LIS").on_alert(move |v: &bool| said.set(format!("alert {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_travel::copy::register(); ely_nsh_base::copy::set("travel", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(price_alert_travel().route("LHR to LIS").on_alert(move |v: &bool| said.set(format!("alert {v}").into())))))
}

#[test]
fn price_alert_travel_overrides_copy() {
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
