//! 0765 VehicleCard: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{vehicle_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(vehicle_card().plate("EL 12345").model("VOLVO FH").state(1).fuel(62.0).details(vec!["182 400 KM".into(), "JAN 12".into(), "A. BERG".into()]).on_log(move || said.set("log".into()))))
}

#[test]
fn vehicle_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:IDLE").unwrap(), "missing {}; on screen: {:?}", "text:IDLE", app.screen().texts());
    app.press("text:TRIP LOG").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:log").unwrap(), "missing {}; on screen: {:?}", "text:said:log", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VC_FIGURES".into(), "QV0S0".into()), ("VC_FUEL".into(), "QV1S0".into()), ("VC_FUEL_WORDS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("VC_LOG".into(), "QV3S0".into()), ("VC_STATES".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("VC_TERMS".into(), "QV5S0 | QV5S1 | QV5S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(vehicle_card().plate("EL 12345").model("VOLVO FH").state(1).fuel(62.0).details(vec!["182 400 KM".into(), "JAN 12".into(), "A. BERG".into()]).on_log(move || said.set("log".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(vehicle_card().plate("EL 12345").model("VOLVO FH").state(1).fuel(62.0).details(vec!["182 400 KM".into(), "JAN 12".into(), "A. BERG".into()]).on_log(move || said.set("log".into()))))
}

#[test]
fn vehicle_card_overrides_copy() {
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
