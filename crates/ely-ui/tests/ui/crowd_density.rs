//! 2496 CrowdDensity: generated from compose; renders and answers its checks.

use ely_nsh_gov::{crowd_density};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(crowd_density().areas(vec!["Gate A".into()]).density(vec![4.6]).limit(4.0).on_act(move || said.set("act".into())))))
}

#[test]
fn crowd_density_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Gate A$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Gate A$/i", app.screen().texts());
    app.press("text:OPEN OVERFLOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:act").unwrap(), "missing {}; on screen: {:?}", "text:said:act", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CR_ACT".into(), "QV0S0".into()), ("CR_AREAS".into(), "QV1S0".into()), ("CR_BODY".into(), "QV2S0".into()), ("CR_ENDS".into(), "QV3S0 | QV3S1".into()), ("CR_OVER".into(), "QV4S0 {n}".into()), ("CR_PEAK".into(), "QV5S0".into()), ("CR_SERIES".into(), "QV6S0 | QV6S1".into()), ("CR_UNIT".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(crowd_density().areas(vec!["Gate A".into()]).density(vec![4.6]).limit(4.0).on_act(move || said.set("act".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(crowd_density().areas(vec!["Gate A".into()]).density(vec![4.6]).limit(4.0).on_act(move || said.set("act".into())))))
}

#[test]
fn crowd_density_overrides_copy() {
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
