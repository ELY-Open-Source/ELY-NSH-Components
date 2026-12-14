//! 2477 TransitFleet: generated from compose; renders and answers its checks.

use ely_nsh_gov::{transit_fleet};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(transit_fleet().buses(vec!["Bus 1204".into(), "Bus 1388".into()]).routes(vec!["12".into(), "40".into()]).states(vec![0, 1]).delays(vec!["0 min".into(), "6 min".into()]).on_select(move |i: &u32| said.set(format!("bus {i}").into())))))
}

#[test]
fn transit_fleet_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(!app.screen().matches("text:/^Bus 1388$/i").unwrap(), "still shows {}; on screen: {:?}", "text:/^Bus 1388$/i", app.screen().texts());
    app.press("text:LATE").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:/^Bus 1388$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:bus 1").unwrap(), "missing {}; on screen: {:?}", "text:said:bus 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TR_BUSES".into(), "QV0S0".into()), ("TR_LINE".into(), "QV1S0 {route} {delay}".into()), ("TR_NONE".into(), "QV2S0".into()), ("TR_STATES".into(), "QV3S0".into()), ("TR_TABS".into(), "QV4S0 | QV4S1 | QV4S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(transit_fleet().buses(vec!["Bus 1204".into(), "Bus 1388".into()]).routes(vec!["12".into(), "40".into()]).states(vec![0, 1]).delays(vec!["0 min".into(), "6 min".into()]).on_select(move |i: &u32| said.set(format!("bus {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(transit_fleet().buses(vec!["Bus 1204".into(), "Bus 1388".into()]).routes(vec!["12".into(), "40".into()]).states(vec![0, 1]).delays(vec!["0 min".into(), "6 min".into()]).on_select(move |i: &u32| said.set(format!("bus {i}").into())))))
}

#[test]
fn transit_fleet_overrides_copy() {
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
