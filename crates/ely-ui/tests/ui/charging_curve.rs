//! 1694 ChargingCurve: generated from compose; renders and answers its checks.

use ely_nsh_car::{charging_curve};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(charging_curve().power(vec![150.0, 120.0]).ticks(vec!["10%".into(), "50%".into()]).details(vec!["150 kW".into()]))))
}

#[test]
fn charging_curve_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/150 kW/").unwrap(), "missing {}; on screen: {:?}", "text:/150 kW/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CV_LABEL".into(), "QV0S0".into()), ("CV_SERIES".into(), "QV1S0".into()), ("CV_SESSION".into(), "QV2S0".into()), ("CV_TAG".into(), "QV3S0".into()), ("CV_TERMS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("CV_UNIT".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_car::copy::register();
    ely_nsh_base::copy::set("car", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(charging_curve().power(vec![150.0, 120.0]).ticks(vec!["10%".into(), "50%".into()]).details(vec!["150 kW".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_car::copy::register(); ely_nsh_base::copy::set("car", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(charging_curve().power(vec![150.0, 120.0]).ticks(vec!["10%".into(), "50%".into()]).details(vec!["150 kW".into()]))))
}

#[test]
fn charging_curve_overrides_copy() {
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
