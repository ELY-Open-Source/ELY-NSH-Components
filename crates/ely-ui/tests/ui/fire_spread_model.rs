//! 2460 FireSpreadModel: generated from compose; renders and answers its checks.

use ely_nsh_gov::{fire_spread_model};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fire_spread_model().conditions(vec!["32 km/h".into()]).sectors(vec!["North ridge".into()]).hours(vec!["+1h".into(), "+2h".into()]).chance(vec![vec![20.0, 60.0]]).burned(vec![40.0, 95.0]))))
}

#[test]
fn fire_spread_model_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^32 km/h$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^32 km/h$/i", app.screen().texts());
    assert!(app.screen().matches("text:/^North ridge$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^North ridge$/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FS_AREA".into(), "QV0S0".into()), ("FS_GRID".into(), "QV1S0".into()), ("FS_LEGEND".into(), "QV2S0 | QV2S1".into()), ("FS_SERIES".into(), "QV3S0".into()), ("FS_TERMS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("FS_UNIT".into(), "QV5S0".into()), ("FS_WEATHER".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fire_spread_model().conditions(vec!["32 km/h".into()]).sectors(vec!["North ridge".into()]).hours(vec!["+1h".into(), "+2h".into()]).chance(vec![vec![20.0, 60.0]]).burned(vec![40.0, 95.0]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fire_spread_model().conditions(vec!["32 km/h".into()]).sectors(vec!["North ridge".into()]).hours(vec!["+1h".into(), "+2h".into()]).chance(vec![vec![20.0, 60.0]]).burned(vec![40.0, 95.0]))))
}

#[test]
fn fire_spread_model_overrides_copy() {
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
