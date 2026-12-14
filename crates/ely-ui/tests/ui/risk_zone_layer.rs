//! 2457 RiskZoneLayer: generated from compose; renders and answers its checks.

use ely_nsh_gov::{risk_zone_layer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(risk_zone_layer().zones(vec!["Low bank".into(), "Hill slope".into()]).levels(vec![3, 0]).kinds(vec!["Flood".into(), "Landslide".into()]).people(vec![1200.0, 300.0]).on_select(move |i: &u32| said.set(format!("zone {i}").into())))))
}

#[test]
fn risk_zone_layer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Hill slope$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Hill slope$/i", app.screen().texts());
    app.press("text:EXTREME >> nth=0").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:/^Hill slope$/i").unwrap(), "still shows {}; on screen: {:?}", "text:/^Hill slope$/i", app.screen().texts());
    app.press("text:/^Low bank$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:zone 0").unwrap(), "missing {}; on screen: {:?}", "text:said:zone 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RZ_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("RZ_FILTERS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4".into()), ("RZ_NONE".into(), "QV2S0".into()), ("RZ_PEOPLE".into(), "QV3S0".into()), ("RZ_RISKS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("RZ_SHOW".into(), "QV5S0".into()), ("RZ_SORT".into(), "QV6S0 {column}".into()), ("RZ_TOTAL".into(), "QV7S0".into()), ("RZ_UNIT".into(), "QV8S0".into()), ("RZ_ZONES".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(risk_zone_layer().zones(vec!["Low bank".into(), "Hill slope".into()]).levels(vec![3, 0]).kinds(vec!["Flood".into(), "Landslide".into()]).people(vec![1200.0, 300.0]).on_select(move |i: &u32| said.set(format!("zone {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(risk_zone_layer().zones(vec!["Low bank".into(), "Hill slope".into()]).levels(vec![3, 0]).kinds(vec!["Flood".into(), "Landslide".into()]).people(vec![1200.0, 300.0]).on_select(move |i: &u32| said.set(format!("zone {i}").into())))))
}

#[test]
fn risk_zone_layer_overrides_copy() {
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
