//! 2488 SchoolZone: generated from compose; renders and answers its checks.

use ely_nsh_gov::{school_zone};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(school_zone().school("Elm Primary").limit("30").live(true).hours(vec!["07:30-09:00".into()]).speeds(vec![28.0, 33.0]))))
}

#[test]
fn school_zone_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Elm Primary$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Elm Primary$/i", app.screen().texts());
    assert!(app.screen().matches("text:/^07:30-09:00$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^07:30-09:00$/i", app.screen().texts());
    assert!(app.screen().matches("label:/Zone beacons Active/i").unwrap(), "missing {}; on screen: {:?}", "label:/Zone beacons Active/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SZ_ACTIVE".into(), "QV0S0".into()), ("SZ_HOURS".into(), "QV1S0".into()), ("SZ_LIMIT".into(), "QV2S0".into()), ("SZ_META".into(), "QV3S0".into()), ("SZ_NONE".into(), "QV4S0".into()), ("SZ_OFF".into(), "QV5S0".into()), ("SZ_ON".into(), "QV6S0".into()), ("SZ_SPEEDS".into(), "QV7S0".into()), ("SZ_UNIT".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(school_zone().school("Elm Primary").limit("30").live(true).hours(vec!["07:30-09:00".into()]).speeds(vec![28.0, 33.0]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(school_zone().school("Elm Primary").limit("30").live(true).hours(vec!["07:30-09:00".into()]).speeds(vec![28.0, 33.0]))))
}

#[test]
fn school_zone_overrides_copy() {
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
