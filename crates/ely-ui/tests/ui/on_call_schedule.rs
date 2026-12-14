//! 1208 OnCallSchedule: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{on_call_schedule};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(on_call_schedule().start("2026-12-07").shifts(vec![vec!["0".into(), "09:00".into(), "17:00".into(), "Ada".into(), "Primary".into()]]).current("Ada").rotation("Primary").on_page(move || said.set("page".into())))))
}

#[test]
fn on_call_schedule_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CALL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:page").unwrap(), "missing {}; on screen: {:?}", "text:said:page", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("OC_LABEL".into(), "QV0S0".into()), ("OC_NOW".into(), "QV1S0".into()), ("OC_STATS".into(), "QV2S0 | QV2S1".into()), ("OC_WEEKDAYS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4 | QV3S5 | QV3S6".into()), ("OC_WORDS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(on_call_schedule().start("2026-12-07").shifts(vec![vec!["0".into(), "09:00".into(), "17:00".into(), "Ada".into(), "Primary".into()]]).current("Ada").rotation("Primary").on_page(move || said.set("page".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(on_call_schedule().start("2026-12-07").shifts(vec![vec!["0".into(), "09:00".into(), "17:00".into(), "Ada".into(), "Primary".into()]]).current("Ada").rotation("Primary").on_page(move || said.set("page".into())))))
}

#[test]
fn on_call_schedule_overrides_copy() {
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
