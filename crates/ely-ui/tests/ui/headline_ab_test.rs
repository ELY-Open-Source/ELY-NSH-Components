//! 2058 HeadlineAbTest: generated from compose; renders and answers its checks.

use ely_nsh_media::{headline_ab_test};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(headline_ab_test().headlines(vec!["A".into(), "B".into()]).views(vec![100, 100]).clicks(vec![5, 9]).on_keep(move |i: &u32| said.set(format!("keep {i}").into())))))
}

#[test]
fn headline_ab_test_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:LEADING").unwrap(), "missing {}; on screen: {:?}", "text:LEADING", app.screen().texts());
    app.press("text:KEEP WINNER >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:keep 1").unwrap(), "missing {}; on screen: {:?}", "text:said:keep 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("HT_CONFIDENCE".into(), "QV0S0".into()), ("HT_KEEP".into(), "QV1S0".into()), ("HT_LEADER".into(), "QV2S0".into()), ("HT_RATE".into(), "QV3S0 {value}".into()), ("HT_STATS".into(), "QV4S0 {views} {clicks}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(headline_ab_test().headlines(vec!["A".into(), "B".into()]).views(vec![100, 100]).clicks(vec![5, 9]).on_keep(move |i: &u32| said.set(format!("keep {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(headline_ab_test().headlines(vec!["A".into(), "B".into()]).views(vec![100, 100]).clicks(vec![5, 9]).on_keep(move |i: &u32| said.set(format!("keep {i}").into())))))
}

#[test]
fn headline_ab_test_overrides_copy() {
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
