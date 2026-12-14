//! 2381 HomeBatteryMode: generated from compose; renders and answers its checks.

use ely_nsh_energy::{home_battery_mode};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(home_battery_mode().charge(0.7).on_mode(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[test]
fn home_battery_mode_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Backup only").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mode 2").unwrap(), "missing {}; on screen: {:?}", "text:said:mode 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("HM_CHARGE".into(), "QV0S0".into()), ("HM_GAUGE".into(), "QV1S0 | QV1S1 | QV1S2 {value}".into()), ("HM_HINTS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("HM_MODE".into(), "QV3S0".into()), ("HM_MODES".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("HM_PERCENT".into(), "QV5S0 {value}".into()), ("HM_RESERVE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(home_battery_mode().charge(0.7).on_mode(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(home_battery_mode().charge(0.7).on_mode(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[test]
fn home_battery_mode_overrides_copy() {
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
