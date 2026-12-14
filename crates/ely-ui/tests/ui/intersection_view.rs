//! 2472 IntersectionView: generated from compose; renders and answers its checks.

use ely_nsh_gov::{intersection_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(intersection_view().junction("5th and Main").approaches(vec!["North".into(), "East".into(), "South".into()]).queues(vec![8.0, 3.0, 5.0]).green(1))))
}

#[test]
fn intersection_view_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^5th and Main$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^5th and Main$/i", app.screen().texts());
    assert!(app.screen().matches("text:/^East$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^East$/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IV_LIVE".into(), "QV0S0".into()), ("IV_PAUSE".into(), "QV1S0".into()), ("IV_PAUSED".into(), "QV2S0".into()), ("IV_PLAY".into(), "QV3S0".into()), ("IV_QUEUES".into(), "QV4S0".into()), ("IV_SERIES".into(), "QV5S0".into()), ("IV_SIGNAL".into(), "QV6S0".into()), ("IV_TERMS".into(), "QV7S0".into()), ("IV_TIMECODE".into(), "QV8S0 {t}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(intersection_view().junction("5th and Main").approaches(vec!["North".into(), "East".into(), "South".into()]).queues(vec![8.0, 3.0, 5.0]).green(1))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(intersection_view().junction("5th and Main").approaches(vec!["North".into(), "East".into(), "South".into()]).queues(vec![8.0, 3.0, 5.0]).green(1))))
}

#[test]
fn intersection_view_overrides_copy() {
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
