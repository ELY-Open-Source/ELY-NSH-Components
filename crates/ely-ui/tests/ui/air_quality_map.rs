//! 2443 AirQualityMap: generated from compose; renders and answers its checks.

use ely_nsh_gov::{air_quality_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(air_quality_map().stations(vec!["Port".into()]).points(vec![vec![1.0, 1.0]]).readings(vec![62.0]).on_pollutant(move |i: &u32| said.set(format!("pollutant {i}").into())))))
}

#[test]
fn air_quality_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Port$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Port$/i", app.screen().texts());
    app.press("text:PM2.5").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pollutant 1").unwrap(), "missing {}; on screen: {:?}", "text:said:pollutant 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AQ_BANDS".into(), "QV0S0 | QV0S1".into()), ("AQ_MAP".into(), "QV1S0".into()), ("AQ_POLLUTANT".into(), "QV2S0".into()), ("AQ_POLLUTANTS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("AQ_SERIES".into(), "QV4S0".into()), ("AQ_STATIONS".into(), "QV5S0".into()), ("AQ_UNIT".into(), "QV6S0".into()), ("AQ_UNITS".into(), "QV7S0 | QV7S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(air_quality_map().stations(vec!["Port".into()]).points(vec![vec![1.0, 1.0]]).readings(vec![62.0]).on_pollutant(move |i: &u32| said.set(format!("pollutant {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(air_quality_map().stations(vec!["Port".into()]).points(vec![vec![1.0, 1.0]]).readings(vec![62.0]).on_pollutant(move |i: &u32| said.set(format!("pollutant {i}").into())))))
}

#[test]
fn air_quality_map_overrides_copy() {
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
