//! 2515 CommunityCenter: generated from compose; renders and answers its checks.

use ely_nsh_gov::{community_center};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(community_center().rooms(vec!["Hall".into(), "Studio".into()]).start("2026-12-07").bookings(vec![vec!["2".into(), "18:00".into(), "20:00".into(), "Choir".into(), "Mrs Gao".into()]]).on_room(move |i: &u32| said.set(format!("room {i}").into())))))
}

#[test]
fn community_center_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Choir$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Choir$/i", app.screen().texts());
    app.press("text:/^Studio$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:room 1").unwrap(), "missing {}; on screen: {:?}", "text:said:room 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CN_BOOK".into(), "QV0S0".into()), ("CN_NOW".into(), "QV1S0".into()), ("CN_ROOMS".into(), "QV2S0".into()), ("CN_TITLE".into(), "QV3S0".into()), ("CN_WEEK".into(), "QV4S0".into()), ("CN_WEEKDAYS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4 | QV5S5 | QV5S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(community_center().rooms(vec!["Hall".into(), "Studio".into()]).start("2026-12-07").bookings(vec![vec!["2".into(), "18:00".into(), "20:00".into(), "Choir".into(), "Mrs Gao".into()]]).on_room(move |i: &u32| said.set(format!("room {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(community_center().rooms(vec!["Hall".into(), "Studio".into()]).start("2026-12-07").bookings(vec![vec!["2".into(), "18:00".into(), "20:00".into(), "Choir".into(), "Mrs Gao".into()]]).on_room(move |i: &u32| said.set(format!("room {i}").into())))))
}

#[test]
fn community_center_overrides_copy() {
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
