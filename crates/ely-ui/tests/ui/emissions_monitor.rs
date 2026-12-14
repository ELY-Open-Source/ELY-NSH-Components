//! 2285 EmissionsMonitor: generated from compose; renders and answers its checks.

use ely_nsh_industry::{emissions_monitor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(emissions_monitor().pollutant("NOx").ticks(vec!["06".into(), "07".into()]).values(vec![80.0, 130.0]).limit(100.0).used(46.0))))
}

#[test]
fn emissions_monitor_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:PERMIT LIMIT EXCEEDED").unwrap(), "missing {}; on screen: {:?}", "text:PERMIT LIMIT EXCEEDED", app.screen().texts());
    assert!(app.screen().matches("text:/^NOx$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^NOx$/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EI_OVER".into(), "QV0S0".into()), ("EI_OVER_BODY".into(), "QV1S0".into()), ("EI_PERCENT".into(), "QV2S0 {value}".into()), ("EI_PERMIT".into(), "QV3S0".into()), ("EI_SERIES".into(), "QV4S0 | QV4S1".into()), ("EI_TITLE".into(), "QV5S0".into()), ("EI_UNIT".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(emissions_monitor().pollutant("NOx").ticks(vec!["06".into(), "07".into()]).values(vec![80.0, 130.0]).limit(100.0).used(46.0))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(emissions_monitor().pollutant("NOx").ticks(vec!["06".into(), "07".into()]).values(vec![80.0, 130.0]).limit(100.0).used(46.0))))
}

#[test]
fn emissions_monitor_overrides_copy() {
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
