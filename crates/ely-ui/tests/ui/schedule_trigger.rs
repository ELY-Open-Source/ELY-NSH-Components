//! 2615 ScheduleTrigger: generated from compose; renders and answers its checks.

use ely_nsh_ai::{ScheduleTriggerEvent, schedule_trigger};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(schedule_trigger().time("09:00").next(vec!["Mon 09:00".into()]).on_change(move |e: &ScheduleTriggerEvent| { let ScheduleTriggerEvent::Change(k, _, _) = e; said.set(format!("every {k}").into()) }))))
}

#[test]
fn schedule_trigger_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Mon 09:00$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Mon 09:00$/i", app.screen().texts());
    app.press("text:WEEKLY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:every 2").unwrap(), "missing {}; on screen: {:?}", "text:said:every 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ST_DAYS".into(), "QV0S0".into()), ("ST_EVERY".into(), "QV1S0".into()), ("ST_NEXT".into(), "QV2S0".into()), ("ST_NONE".into(), "QV3S0".into()), ("ST_PERIODS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("ST_TIME".into(), "QV5S0".into()), ("ST_WEEKDAYS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5 | QV6S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(schedule_trigger().time("09:00").next(vec!["Mon 09:00".into()]).on_change(move |e: &ScheduleTriggerEvent| { let ScheduleTriggerEvent::Change(k, _, _) = e; said.set(format!("every {k}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(schedule_trigger().time("09:00").next(vec!["Mon 09:00".into()]).on_change(move |e: &ScheduleTriggerEvent| { let ScheduleTriggerEvent::Change(k, _, _) = e; said.set(format!("every {k}").into()) }))))
}

#[test]
fn schedule_trigger_overrides_copy() {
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
