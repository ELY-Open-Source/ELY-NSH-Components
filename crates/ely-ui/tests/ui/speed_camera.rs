//! 2481 SpeedCamera: generated from compose; renders and answers its checks.

use ely_nsh_gov::{speed_camera};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(speed_camera().camera("Ring Rd km 7").limit(60.0).speed(74.0).hours(vec!["08".into()]).speeds(vec![vec![48.0, 55.0, 62.0]]).captures(vec!["B·82K19 74 km/h".into()]))))
}

#[test]
fn speed_camera_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Ring Rd km 7$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Ring Rd km 7$/i", app.screen().texts());
    assert!(app.screen().matches("text:/^B·82K19 74 km/h$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^B·82K19 74 km/h$/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SC_CAPTURES".into(), "QV0S0".into()), ("SC_DIAL".into(), "QV1S0".into()), ("SC_DIAL_WORDS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("SC_HOURS".into(), "QV3S0".into()), ("SC_LIMIT".into(), "QV4S0 {n}".into()), ("SC_NONE".into(), "QV5S0".into()), ("SC_UNIT".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(speed_camera().camera("Ring Rd km 7").limit(60.0).speed(74.0).hours(vec!["08".into()]).speeds(vec![vec![48.0, 55.0, 62.0]]).captures(vec!["B·82K19 74 km/h".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(speed_camera().camera("Ring Rd km 7").limit(60.0).speed(74.0).hours(vec!["08".into()]).speeds(vec![vec![48.0, 55.0, 62.0]]).captures(vec!["B·82K19 74 km/h".into()]))))
}

#[test]
fn speed_camera_overrides_copy() {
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
