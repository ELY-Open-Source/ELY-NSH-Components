//! 2190 MotorStatus: generated from compose; renders and answers its checks.

use ely_nsh_industry::{motor_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(motor_status().name("M-7").amps(42.0).rated(50.0).readings(vec!["68 °C".into(), "1480 rpm".into(), "2.1 mm/s".into()]).state(2))))
}

#[test]
fn motor_status_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/1480/").unwrap(), "missing {}; on screen: {:?}", "text:/1480/", app.screen().texts());
    assert!(app.screen().matches("label:Fault").unwrap(), "missing {}; on screen: {:?}", "label:Fault", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MS_CURRENT".into(), "QV0S0".into()), ("MS_GAUGE".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("MS_READINGS".into(), "QV2S0".into()), ("MS_STATES".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("MS_TERMS".into(), "QV4S0 | QV4S1 | QV4S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(motor_status().name("M-7").amps(42.0).rated(50.0).readings(vec!["68 °C".into(), "1480 rpm".into(), "2.1 mm/s".into()]).state(2))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(motor_status().name("M-7").amps(42.0).rated(50.0).readings(vec!["68 °C".into(), "1480 rpm".into(), "2.1 mm/s".into()]).state(2))))
}

#[test]
fn motor_status_overrides_copy() {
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
