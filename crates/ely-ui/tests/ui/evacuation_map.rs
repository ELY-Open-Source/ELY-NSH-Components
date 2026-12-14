//! 2273 EvacuationMap: generated from compose; renders and answers its checks.

use ely_nsh_industry::{evacuation_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(evacuation_map().figures(vec!["12".into(), "140".into(), "3".into()]).exits(vec!["Gate A".into()]).distances(vec!["40 m".into()]).on_route(move |i: &u32| said.set(format!("route {i}").into())))))
}

#[test]
fn evacuation_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Gate A$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:route 0").unwrap(), "missing {}; on screen: {:?}", "text:said:route 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EM_EMPTY".into(), "QV0S0".into()), ("EM_EXITS".into(), "QV1S0".into()), ("EM_HEADCOUNT".into(), "QV2S0".into()), ("EM_NO_PLAN".into(), "QV3S0".into()), ("EM_PLAN".into(), "QV4S0".into()), ("EM_TERMS".into(), "QV5S0 | QV5S1 | QV5S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(evacuation_map().figures(vec!["12".into(), "140".into(), "3".into()]).exits(vec!["Gate A".into()]).distances(vec!["40 m".into()]).on_route(move |i: &u32| said.set(format!("route {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(evacuation_map().figures(vec!["12".into(), "140".into(), "3".into()]).exits(vec!["Gate A".into()]).distances(vec!["40 m".into()]).on_route(move |i: &u32| said.set(format!("route {i}").into())))))
}

#[test]
fn evacuation_map_overrides_copy() {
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
