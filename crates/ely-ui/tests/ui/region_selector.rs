//! 1248 RegionSelector: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{region_selector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(region_selector().continents(vec!["Europe".into(), "Asia".into()]).regions(vec!["eu-west-1".into(), "ap-east-1".into()]).owners(vec![0, 1]).latencies(vec![24.0, 180.0]).on_change(move |r: &String| said.set(format!("region {r}").into())))))
}

#[test]
fn region_selector_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ASIA").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:/ap-east-1/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:region ap-east-1").unwrap(), "missing {}; on screen: {:?}", "text:said:region ap-east-1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RG_CHOSEN".into(), "QV0S0 {region}".into()), ("RG_CONTINENT".into(), "QV1S0".into()), ("RG_LINE".into(), "QV2S0 {region} {ms}".into()), ("RG_REGIONS".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(region_selector().continents(vec!["Europe".into(), "Asia".into()]).regions(vec!["eu-west-1".into(), "ap-east-1".into()]).owners(vec![0, 1]).latencies(vec![24.0, 180.0]).on_change(move |r: &String| said.set(format!("region {r}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(region_selector().continents(vec!["Europe".into(), "Asia".into()]).regions(vec!["eu-west-1".into(), "ap-east-1".into()]).owners(vec![0, 1]).latencies(vec![24.0, 180.0]).on_change(move |r: &String| said.set(format!("region {r}").into())))))
}

#[test]
fn region_selector_overrides_copy() {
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
