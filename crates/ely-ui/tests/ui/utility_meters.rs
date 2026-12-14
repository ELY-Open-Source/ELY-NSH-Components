//! 2286 UtilityMeters: generated from compose; renders and answers its checks.

use ely_nsh_industry::{utility_meters};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(utility_meters().rows(vec![vec!["EM-01 Main".into(), "184220".into(), "191870".into(), "7650 kWh".into()]]).total("7650 kWh"))))
}

#[test]
fn utility_meters_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^EM\\-01 Main$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^EM\\-01 Main$/i", app.screen().texts());
    assert!(app.screen().matches("text:/7650 kWh/i >> nth=1").unwrap(), "missing {}; on screen: {:?}", "text:/7650 kWh/i >> nth=1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("UM_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("UM_EDIT".into(), "QV1S0 {cell}".into()), ("UM_INVALID".into(), "QV2S0".into()), ("UM_TITLE".into(), "QV3S0".into()), ("UM_TOTAL".into(), "QV4S0 {total}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(utility_meters().rows(vec![vec!["EM-01 Main".into(), "184220".into(), "191870".into(), "7650 kWh".into()]]).total("7650 kWh"))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(utility_meters().rows(vec![vec!["EM-01 Main".into(), "184220".into(), "191870".into(), "7650 kWh".into()]]).total("7650 kWh"))))
}

#[test]
fn utility_meters_overrides_copy() {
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
