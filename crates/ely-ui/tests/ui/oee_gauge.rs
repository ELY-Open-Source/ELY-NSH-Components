//! 2206 OeeGauge: generated from compose; renders and answers its checks.

use ely_nsh_industry::{oee_gauge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(oee_gauge().availability(90.0).performance(95.0).quality(99.0).target(85.0))))
}

#[test]
fn oee_gauge_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/OEE/").unwrap(), "missing {}; on screen: {:?}", "label:/OEE/", app.screen().texts());
    assert!(app.screen().matches("text:/85/").unwrap(), "missing {}; on screen: {:?}", "text:/85/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("OE_AVAILABILITY".into(), "QV0S0".into()), ("OE_ENDS".into(), "QV1S0 | QV1S1".into()), ("OE_PERCENT".into(), "QV2S0 {value}".into()), ("OE_PERFORMANCE".into(), "QV3S0".into()), ("OE_QUALITY".into(), "QV4S0".into()), ("OE_TARGET".into(), "QV5S0 {n}".into()), ("OE_TITLE".into(), "QV6S0".into()), ("OE_UNIT".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(oee_gauge().availability(90.0).performance(95.0).quality(99.0).target(85.0))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(oee_gauge().availability(90.0).performance(95.0).quality(99.0).target(85.0))))
}

#[test]
fn oee_gauge_overrides_copy() {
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
