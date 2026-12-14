//! 2445 BuildingInfo: generated from compose; renders and answers its checks.

use ely_nsh_gov::{building_info};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(building_info().name("Harbor Tower").address("8 Quay St").facts(vec!["32".into()]).records(vec!["City Estates Ltd".into(), "Fire check passed".into()]).on_tab(move |i: &u32| said.set(format!("tab {i}").into())))))
}

#[test]
fn building_info_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Harbor Tower$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Harbor Tower$/i", app.screen().texts());
    app.press("text:INSPECTIONS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tab 1").unwrap(), "missing {}; on screen: {:?}", "text:said:tab 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BI_FACTS".into(), "QV0S0".into()), ("BI_NO_PHOTO".into(), "QV1S0".into()), ("BI_PHOTO".into(), "QV2S0".into()), ("BI_RECORDS".into(), "QV3S0".into()), ("BI_TABS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("BI_TERMS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(building_info().name("Harbor Tower").address("8 Quay St").facts(vec!["32".into()]).records(vec!["City Estates Ltd".into(), "Fire check passed".into()]).on_tab(move |i: &u32| said.set(format!("tab {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(building_info().name("Harbor Tower").address("8 Quay St").facts(vec!["32".into()]).records(vec!["City Estates Ltd".into(), "Fire check passed".into()]).on_tab(move |i: &u32| said.set(format!("tab {i}").into())))))
}

#[test]
fn building_info_overrides_copy() {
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
