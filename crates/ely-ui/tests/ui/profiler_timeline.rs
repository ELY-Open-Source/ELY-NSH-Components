//! 1214 ProfilerTimeline: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{profiler_timeline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(profiler_timeline().frames(vec![6.0, 12.0]).breakdown(vec![vec![3.0, 1.0, 2.0], vec![8.0, 2.0, 2.0]]).budget(10.0))))
}

#[test]
fn profiler_timeline_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Script$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Script$/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PF_FRAME".into(), "QV0S0".into()), ("PF_FRAME_N".into(), "QV1S0 {n}".into()), ("PF_LABEL".into(), "QV2S0".into()), ("PF_LOADED".into(), "QV3S0".into()), ("PF_MS".into(), "QV4S0 {n}".into()), ("PF_OVER".into(), "QV5S0 {n}".into()), ("PF_PARTS".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("PF_SCRUB".into(), "QV7S0".into()), ("PF_UNIT".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(profiler_timeline().frames(vec![6.0, 12.0]).breakdown(vec![vec![3.0, 1.0, 2.0], vec![8.0, 2.0, 2.0]]).budget(10.0))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(profiler_timeline().frames(vec![6.0, 12.0]).breakdown(vec![vec![3.0, 1.0, 2.0], vec![8.0, 2.0, 2.0]]).budget(10.0))))
}

#[test]
fn profiler_timeline_overrides_copy() {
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
