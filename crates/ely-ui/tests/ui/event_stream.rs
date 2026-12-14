//! 2436 EventStream: generated from compose; renders and answers its checks.

use ely_nsh_gov::{event_stream};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(event_stream().sources(vec!["Sensor 14".into()]).events(vec!["Manhole cover lifted".into()]).kinds(vec!["Roads".into()]).times(vec!["09:12".into()]).live(true))))
}

#[test]
fn event_stream_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Manhole cover lifted$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Manhole cover lifted$/i", app.screen().texts());
    assert!(app.screen().matches("label:/Event stream Live/i").unwrap(), "missing {}; on screen: {:?}", "label:/Event stream Live/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ES_FEED".into(), "QV0S0".into()), ("ES_HELD".into(), "QV1S0".into()), ("ES_LIVE".into(), "QV2S0".into()), ("ES_LOG".into(), "QV3S0".into()), ("ES_WORDS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 | QV4S5".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(event_stream().sources(vec!["Sensor 14".into()]).events(vec!["Manhole cover lifted".into()]).kinds(vec!["Roads".into()]).times(vec!["09:12".into()]).live(true))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(event_stream().sources(vec!["Sensor 14".into()]).events(vec!["Manhole cover lifted".into()]).kinds(vec!["Roads".into()]).times(vec!["09:12".into()]).live(true))))
}

#[test]
fn event_stream_overrides_copy() {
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
