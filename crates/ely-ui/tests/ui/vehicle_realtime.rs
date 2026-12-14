//! 1753 VehicleRealtime: generated from compose; renders and answers its checks.

use ely_nsh_travel::{vehicle_realtime};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vehicle_realtime().next("Mill Lane").progress(40.0))))
}

#[test]
fn vehicle_realtime_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/mill lane/i").unwrap(), "missing {}; on screen: {:?}", "text:/mill lane/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VR_DUE".into(), "QV0S0".into()), ("VR_FULL".into(), "QV1S0".into()), ("VR_FULL_READ".into(), "QV2S0 {value}".into()), ("VR_HERE".into(), "QV3S0".into()), ("VR_LIVE".into(), "QV4S0".into()), ("VR_PERCENT".into(), "QV5S0 {value}".into()), ("VR_TITLE".into(), "QV6S0".into()), ("VR_TO_NEXT".into(), "QV7S0".into()), ("VR_UNITS".into(), "QV8S0 | QV8S1 | QV8S2 | QV8S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_travel::copy::register();
    ely_nsh_base::copy::set("travel", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vehicle_realtime().next("Mill Lane").progress(40.0))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_travel::copy::register(); ely_nsh_base::copy::set("travel", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vehicle_realtime().next("Mill Lane").progress(40.0))))
}

#[test]
fn vehicle_realtime_overrides_copy() {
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
