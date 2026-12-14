//! 2478 BikeLaneUsage: generated from compose; renders and answers its checks.

use ely_nsh_gov::{bike_lane_usage};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bike_lane_usage().lanes(vec!["Canal path".into()]).hourly(vec![vec![120.0, 340.0]]).hours(vec!["07".into(), "08".into()]))))
}

#[test]
fn bike_lane_usage_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Canal path$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Canal path$/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BL_HOURLY".into(), "QV0S0".into()), ("BL_SERIES".into(), "QV1S0".into()), ("BL_TOTALS".into(), "QV2S0".into()), ("BL_UNIT".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bike_lane_usage().lanes(vec!["Canal path".into()]).hourly(vec![vec![120.0, 340.0]]).hours(vec!["07".into(), "08".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bike_lane_usage().lanes(vec!["Canal path".into()]).hourly(vec![vec![120.0, 340.0]]).hours(vec!["07".into(), "08".into()]))))
}

#[test]
fn bike_lane_usage_overrides_copy() {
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
