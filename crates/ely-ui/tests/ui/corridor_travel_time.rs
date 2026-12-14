//! 2487 CorridorTravelTime: generated from compose; renders and answers its checks.

use ely_nsh_gov::{corridor_travel_time};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(corridor_travel_time().corridors(vec!["Ring Rd".into()]).now(vec![34.0]).usual(vec![22.0]).samples(vec![vec![20.0, 34.0]]).on_select(move |i: &u32| said.set(format!("corridor {i}").into())))))
}

#[test]
fn corridor_travel_time_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:+12").unwrap(), "missing {}; on screen: {:?}", "text:+12", app.screen().texts());
    app.press("text:/^Ring Rd$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:corridor 0").unwrap(), "missing {}; on screen: {:?}", "text:said:corridor 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CT_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("CT_NONE".into(), "QV1S0".into()), ("CT_SORT".into(), "QV2S0 {column}".into()), ("CT_SPREAD".into(), "QV3S0".into()), ("CT_TABLE".into(), "QV4S0".into()), ("CT_UNIT".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(corridor_travel_time().corridors(vec!["Ring Rd".into()]).now(vec![34.0]).usual(vec![22.0]).samples(vec![vec![20.0, 34.0]]).on_select(move |i: &u32| said.set(format!("corridor {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(corridor_travel_time().corridors(vec!["Ring Rd".into()]).now(vec![34.0]).usual(vec![22.0]).samples(vec![vec![20.0, 34.0]]).on_select(move |i: &u32| said.set(format!("corridor {i}").into())))))
}

#[test]
fn corridor_travel_time_overrides_copy() {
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
