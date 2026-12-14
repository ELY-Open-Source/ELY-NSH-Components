//! 1974 TopicFollow: generated from compose; renders and answers its checks.

use ely_nsh_media::{topic_follow};
use nsh_core::prelude::*;

use crate::start_on;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(topic_follow().topics(vec!["Space".into(), "Rail".into()]).on_change(move |v: &Vec<String>| said.set(format!("follow {}", v.len()).into())))))
}

#[test]
fn topic_follow_answers_its_checks() {
    let (mut app, _) = start_on::<Probe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    app.pause_clock().unwrap();
    app.press("text:RAIL").unwrap();
    app.run_for(std::time::Duration::from_millis(200)).unwrap();
    assert!(app.screen().matches("text:said:follow 1").unwrap(), "missing {}; on screen: {:?}", "text:said:follow 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TF_ADDED".into(), "QV0S0".into()), ("TF_COUNT".into(), "QV1S0 {n}".into()), ("TF_DISMISS".into(), "QV2S0".into()), ("TF_LABEL".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(topic_follow().topics(vec!["Space".into(), "Rail".into()]).on_change(move |v: &Vec<String>| said.set(format!("follow {}", v.len()).into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(topic_follow().topics(vec!["Space".into(), "Rail".into()]).on_change(move |v: &Vec<String>| said.set(format!("follow {}", v.len()).into())))))
}

#[test]
fn topic_follow_overrides_copy() {
    let mut pre_app = crate::start_bare::<PreCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    pre_app.pause_clock().unwrap();
    let pre = crate::screen_texts(&pre_app);
    let mut live = crate::start_bare::<LiveCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    live.pause_clock().unwrap();
    let before = crate::screen_texts(&live);
    live.press_key("ctrl+shift+f12").unwrap();
    assert!(live.settle(), "the app never settled");
    let after = crate::screen_texts(&live);
    assert_eq!(after, pre, "live override diverged from pre-set mount");
    assert_ne!(after, before, "overriding copy did not change visible text");
    assert!(after.iter().any(|t| t.to_uppercase().contains("QV")), "missing override token on screen: {after:?}");
}
