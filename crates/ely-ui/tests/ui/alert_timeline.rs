//! 1207 AlertTimeline: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{alert_timeline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(alert_timeline().alerts(vec!["CPU high".into()]).hours(vec!["09".into(), "10".into()]).counts(vec![vec![1.0, 3.0]]).firings(vec!["CPU high on web-1".into()]).times(vec!["10:04".into()]).on_firing(move |i: &u32| said.set(format!("fire {i}").into())))))
}

#[test]
fn alert_timeline_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:10").unwrap(), "missing {}; on screen: {:?}", "text:10", app.screen().texts());
    app.press("text:/web-1/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:fire 0").unwrap(), "missing {}; on screen: {:?}", "text:said:fire 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AT_LABEL".into(), "QV0S0".into()), ("AT_LEGEND".into(), "QV1S0 | QV1S1".into()), ("AT_NOW".into(), "QV2S0".into()), ("AT_RECENT".into(), "QV3S0".into()), ("AT_STATS".into(), "QV4S0".into()), ("AT_STAT_NAMES".into(), "QV5S0 | QV5S1 | QV5S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(alert_timeline().alerts(vec!["CPU high".into()]).hours(vec!["09".into(), "10".into()]).counts(vec![vec![1.0, 3.0]]).firings(vec!["CPU high on web-1".into()]).times(vec!["10:04".into()]).on_firing(move |i: &u32| said.set(format!("fire {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(alert_timeline().alerts(vec!["CPU high".into()]).hours(vec!["09".into(), "10".into()]).counts(vec![vec![1.0, 3.0]]).firings(vec!["CPU high on web-1".into()]).times(vec!["10:04".into()]).on_firing(move |i: &u32| said.set(format!("fire {i}").into())))))
}

#[test]
fn alert_timeline_overrides_copy() {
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
