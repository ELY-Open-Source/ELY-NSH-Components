//! 0767 TripTimeline: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{trip_timeline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(trip_timeline().stops(vec!["DEPOT".into(), "OSLO S".into()]).times(vec!["08:00 / 08:02".into(), "08:40".into()]).at(1).driven(0.5).on_select(move |i: &u32| said.set(format!("stop {i}").into()))))
}

#[test]
fn trip_timeline_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DEPOT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:stop 0").unwrap(), "missing {}; on screen: {:?}", "text:said:stop 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TT_DONE".into(), "QV0S0 {step}".into()), ("TT_DRIVEN".into(), "QV1S0".into()), ("TT_FORMAT".into(), "QV2S0 {value}".into()), ("TT_LABEL".into(), "QV3S0".into()), ("TT_STEP".into(), "QV4S0 {n} {total} {step}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(trip_timeline().stops(vec!["DEPOT".into(), "OSLO S".into()]).times(vec!["08:00 / 08:02".into(), "08:40".into()]).at(1).driven(0.5).on_select(move |i: &u32| said.set(format!("stop {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(trip_timeline().stops(vec!["DEPOT".into(), "OSLO S".into()]).times(vec!["08:00 / 08:02".into(), "08:40".into()]).at(1).driven(0.5).on_select(move |i: &u32| said.set(format!("stop {i}").into()))))
}

#[test]
fn trip_timeline_overrides_copy() {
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
