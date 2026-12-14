//! 2278 AccessZoneControl: generated from compose; renders and answers its checks.

use ely_nsh_industry::{AccessZoneControlEvent, access_zone_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(access_zone_control().zones(vec!["Server room".into(), "Lab".into()]).occupancy(vec!["2 inside".into(), "Empty".into()]).locked(vec![0]).on_lock(move |e: &AccessZoneControlEvent| { let AccessZoneControlEvent::Lock(z, v) = e; said.set(format!("lock {z} {v}").into()) }))))
}

#[test]
fn access_zone_control_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Lab$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:/Lab/i >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:lock 1 true").unwrap(), "missing {}; on screen: {:?}", "text:said:lock 1 true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AZ_EMPTY".into(), "QV0S0".into()), ("AZ_HINT".into(), "QV1S0".into()), ("AZ_LOCK".into(), "QV2S0 {zone}".into()), ("AZ_LOCKED".into(), "QV3S0".into()), ("AZ_OPEN".into(), "QV4S0".into()), ("AZ_ZONES".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(access_zone_control().zones(vec!["Server room".into(), "Lab".into()]).occupancy(vec!["2 inside".into(), "Empty".into()]).locked(vec![0]).on_lock(move |e: &AccessZoneControlEvent| { let AccessZoneControlEvent::Lock(z, v) = e; said.set(format!("lock {z} {v}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(access_zone_control().zones(vec!["Server room".into(), "Lab".into()]).occupancy(vec!["2 inside".into(), "Empty".into()]).locked(vec![0]).on_lock(move |e: &AccessZoneControlEvent| { let AccessZoneControlEvent::Lock(z, v) = e; said.set(format!("lock {z} {v}").into()) }))))
}

#[test]
fn access_zone_control_overrides_copy() {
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
