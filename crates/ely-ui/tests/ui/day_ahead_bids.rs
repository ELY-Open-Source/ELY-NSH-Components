//! 2357 DayAheadBids: generated from compose; renders and answers its checks.

use ely_nsh_energy::{day_ahead_bids};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(day_ahead_bids().hours(vec!["H08".into()]).bids(vec![vec!["40".into(), "62.5".into()]]).on_submit(move || said.set("submit".into())))))
}

#[test]
fn day_ahead_bids_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:62.5").unwrap(), "missing {}; on screen: {:?}", "text:62.5", app.screen().texts());
    app.press("text:SUBMIT BIDS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:submit").unwrap(), "missing {}; on screen: {:?}", "text:said:submit", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DA_CLOSED".into(), "QV0S0".into()), ("DA_CLOSES".into(), "QV1S0".into()), ("DA_COLUMNS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("DA_EDIT".into(), "QV3S0 {cell}".into()), ("DA_INVALID".into(), "QV4S0".into()), ("DA_SUBMIT".into(), "QV5S0".into()), ("DA_TITLE".into(), "QV6S0".into()), ("DA_UNITS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(day_ahead_bids().hours(vec!["H08".into()]).bids(vec![vec!["40".into(), "62.5".into()]]).on_submit(move || said.set("submit".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(day_ahead_bids().hours(vec!["H08".into()]).bids(vec![vec!["40".into(), "62.5".into()]]).on_submit(move || said.set("submit".into())))))
}

#[test]
fn day_ahead_bids_overrides_copy() {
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
