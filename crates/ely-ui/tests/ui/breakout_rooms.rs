//! 0955 BreakoutRooms: generated from compose; renders and answers its checks.

use ely_nsh_education::{breakout_rooms};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(breakout_rooms().rooms(vec!["Room A".into(), "Room B".into()]).students(vec!["Omar".into(), "Lina".into()]).lanes(vec![0, 1]).minutes(15.0).on_open(move |m: &f64| said.set(format!("open {m}").into()))))
}

#[test]
fn breakout_rooms_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:OPEN ROOMS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 15").unwrap(), "missing {}; on screen: {:?}", "text:said:open 15", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BR_EMPTY".into(), "QV0S0".into()), ("BR_LABEL".into(), "QV1S0".into()), ("BR_MINUTES".into(), "QV2S0".into()), ("BR_OPEN".into(), "QV3S0".into()), ("BR_SHIFT".into(), "QV4S0 {card} {column}".into()), ("BR_SHUFFLE".into(), "QV5S0".into()), ("BR_UNIT".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(breakout_rooms().rooms(vec!["Room A".into(), "Room B".into()]).students(vec!["Omar".into(), "Lina".into()]).lanes(vec![0, 1]).minutes(15.0).on_open(move |m: &f64| said.set(format!("open {m}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(breakout_rooms().rooms(vec!["Room A".into(), "Room B".into()]).students(vec!["Omar".into(), "Lina".into()]).lanes(vec![0, 1]).minutes(15.0).on_open(move |m: &f64| said.set(format!("open {m}").into()))))
}

#[test]
fn breakout_rooms_overrides_copy() {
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
