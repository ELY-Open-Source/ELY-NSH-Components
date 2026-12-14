//! 2459 EarthquakeFeed: generated from compose; renders and answers its checks.

use ely_nsh_gov::{earthquake_feed};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(earthquake_feed().places(vec!["Coast 40 km E".into()]).magnitudes(vec![4.6]).depths(vec![10.0]).times(vec!["09:41".into()]).on_safety(move || said.set("safety".into())))))
}

#[test]
fn earthquake_feed_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Coast 40 km E$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Coast 40 km E$/i", app.screen().texts());
    app.press("text:SAFETY ADVICE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:safety").unwrap(), "missing {}; on screen: {:?}", "text:said:safety", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EQ_ACTIONS".into(), "QV0S0 | QV0S1".into()), ("EQ_BODY".into(), "QV1S0".into()), ("EQ_COLUMNS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("EQ_LATEST".into(), "QV3S0 {m} {place}".into()), ("EQ_NEW".into(), "QV4S0".into()), ("EQ_NONE".into(), "QV5S0".into()), ("EQ_RECENT".into(), "QV6S0".into()), ("EQ_SORT".into(), "QV7S0 {column}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(earthquake_feed().places(vec!["Coast 40 km E".into()]).magnitudes(vec![4.6]).depths(vec![10.0]).times(vec!["09:41".into()]).on_safety(move || said.set("safety".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(earthquake_feed().places(vec!["Coast 40 km E".into()]).magnitudes(vec![4.6]).depths(vec![10.0]).times(vec!["09:41".into()]).on_safety(move || said.set("safety".into())))))
}

#[test]
fn earthquake_feed_overrides_copy() {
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
