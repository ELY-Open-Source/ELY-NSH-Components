//! 0732 CycleCountTask: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{CycleCountTaskEvent, cycle_count_task};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cycle_count_task().bin("A-01-03").sku("LAMP-OAK").system(12.0).on_submit(move |e: &CycleCountTaskEvent| { let CycleCountTaskEvent::Submit(n, _) = e; said.set(format!("count {n}").into()) })))
}

#[test]
fn cycle_count_task_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:POST COUNT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:count 0").unwrap(), "missing {}; on screen: {:?}", "text:said:count 0", app.screen().texts());
    assert!(app.screen().matches("text:VARIANCE").unwrap(), "missing {}; on screen: {:?}", "text:VARIANCE", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CC_COUNT".into(), "QV0S0".into()), ("CC_REASON".into(), "QV1S0".into()), ("CC_REASONS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("CC_SUBMIT".into(), "QV3S0".into()), ("CC_VARIANCE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cycle_count_task().bin("A-01-03").sku("LAMP-OAK").system(12.0).on_submit(move |e: &CycleCountTaskEvent| { let CycleCountTaskEvent::Submit(n, _) = e; said.set(format!("count {n}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cycle_count_task().bin("A-01-03").sku("LAMP-OAK").system(12.0).on_submit(move |e: &CycleCountTaskEvent| { let CycleCountTaskEvent::Submit(n, _) = e; said.set(format!("count {n}").into()) })))
}

#[test]
fn cycle_count_task_overrides_copy() {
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
