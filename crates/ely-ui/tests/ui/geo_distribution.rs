//! 1081 GeoDistribution: generated from compose; renders and answers its checks.

use ely_nsh_saas::{geo_distribution};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(geo_distribution().regions(vec!["Norway".into(), "Japan".into()]).values(vec![40.0, 90.0]).unit("users").on_select(move |i: &u32| said.set(format!("region {i}").into()))))
}

#[test]
fn geo_distribution_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TABLE").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:Japan").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:region 1").unwrap(), "missing {}; on screen: {:?}", "text:said:region 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GD_COLUMNS".into(), "QV0S0 | QV0S1".into()), ("GD_EMPTY".into(), "QV1S0".into()), ("GD_LABEL".into(), "QV2S0".into()), ("GD_SORT".into(), "QV3S0 {column}".into()), ("GD_VIEW".into(), "QV4S0".into()), ("GD_VIEWS".into(), "QV5S0 | QV5S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(geo_distribution().regions(vec!["Norway".into(), "Japan".into()]).values(vec![40.0, 90.0]).unit("users").on_select(move |i: &u32| said.set(format!("region {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(geo_distribution().regions(vec!["Norway".into(), "Japan".into()]).values(vec![40.0, 90.0]).unit("users").on_select(move |i: &u32| said.set(format!("region {i}").into()))))
}

#[test]
fn geo_distribution_overrides_copy() {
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
