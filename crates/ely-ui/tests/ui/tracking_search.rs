//! 0705 TrackingSearch: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{tracking_search};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tracking_search().recent(vec!["1Z999AA10123".into()]).on_track(move |n: &String| said.set(format!("track {n}").into()))))
}

#[test]
fn tracking_search_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:1Z999AA10123").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:track 1Z999AA10123").unwrap(), "missing {}; on screen: {:?}", "text:said:track 1Z999AA10123", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TS_CLEAR".into(), "QV0S0".into()), ("TS_LABEL".into(), "QV1S0".into()), ("TS_NONE".into(), "QV2S0".into()), ("TS_PLACEHOLDER".into(), "QV3S0".into()), ("TS_RECENT".into(), "QV4S0".into()), ("TS_SHORT".into(), "QV5S0".into()), ("TS_SHORT_BODY".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tracking_search().recent(vec!["1Z999AA10123".into()]).on_track(move |n: &String| said.set(format!("track {n}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tracking_search().recent(vec!["1Z999AA10123".into()]).on_track(move |n: &String| said.set(format!("track {n}").into()))))
}

#[test]
fn tracking_search_overrides_copy() {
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
