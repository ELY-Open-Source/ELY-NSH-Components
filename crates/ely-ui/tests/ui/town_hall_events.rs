//! 2525 TownHallEvents: generated from compose; renders and answers its checks.

use ely_nsh_gov::{TownHallEventsEvent, town_hall_events};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(town_hall_events().meetings(vec!["Park plan hearing".into(), "Budget forum".into()]).dates(vec!["Dec 12 19:00".into(), "Dec 18 18:30".into()]).places(vec!["City Hall".into(), "Library".into()]).on_going(move |e: &TownHallEventsEvent| { let TownHallEventsEvent::Going(i, b) = e; said.set(format!("going {i} {b}").into()) }))))
}

#[test]
fn town_hall_events_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Budget forum$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:ATTENDING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:going 1 true").unwrap(), "missing {}; on screen: {:?}", "text:said:going 1 true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TH_GOING".into(), "QV0S0".into()), ("TH_MEETINGS".into(), "QV1S0".into()), ("TH_NOW".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(town_hall_events().meetings(vec!["Park plan hearing".into(), "Budget forum".into()]).dates(vec!["Dec 12 19:00".into(), "Dec 18 18:30".into()]).places(vec!["City Hall".into(), "Library".into()]).on_going(move |e: &TownHallEventsEvent| { let TownHallEventsEvent::Going(i, b) = e; said.set(format!("going {i} {b}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(town_hall_events().meetings(vec!["Park plan hearing".into(), "Budget forum".into()]).dates(vec!["Dec 12 19:00".into(), "Dec 18 18:30".into()]).places(vec!["City Hall".into(), "Library".into()]).on_going(move |e: &TownHallEventsEvent| { let TownHallEventsEvent::Going(i, b) = e; said.set(format!("going {i} {b}").into()) }))))
}

#[test]
fn town_hall_events_overrides_copy() {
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
