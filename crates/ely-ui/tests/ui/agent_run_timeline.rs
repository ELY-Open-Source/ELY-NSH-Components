//! 2546 AgentRunTimeline: generated from compose; renders and answers its checks.

use ely_nsh_ai::{agent_run_timeline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(agent_run_timeline().run("Run 42").elapsed("1:12").steps(vec!["Plan".into(), "Search".into()]).times(vec!["09:00".into(), "09:01".into()]).details(vec!["".into(), "".into()]).current(1).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn agent_run_timeline_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Plan$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
    assert!(app.screen().matches("text:/Run 42/i").unwrap(), "missing {}; on screen: {:?}", "text:/Run 42/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RT_DONE".into(), "QV0S0".into()), ("RT_NOW".into(), "QV1S0".into()), ("RT_PERCENT".into(), "QV2S0 {value}".into()), ("RT_TITLE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(agent_run_timeline().run("Run 42").elapsed("1:12").steps(vec!["Plan".into(), "Search".into()]).times(vec!["09:00".into(), "09:01".into()]).details(vec!["".into(), "".into()]).current(1).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(agent_run_timeline().run("Run 42").elapsed("1:12").steps(vec!["Plan".into(), "Search".into()]).times(vec!["09:00".into(), "09:01".into()]).details(vec!["".into(), "".into()]).current(1).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn agent_run_timeline_overrides_copy() {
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
