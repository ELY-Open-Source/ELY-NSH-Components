//! 2544 ContextWindowMeter: generated from compose; renders and answers its checks.

use ely_nsh_ai::{context_window_meter};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(context_window_meter().used(170000.0).limit(200000.0).sizes(vec![4.0, 12.0, 140.0, 14.0]))))
}

#[test]
fn context_window_meter_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Capacity Near limit/i").unwrap(), "missing {}; on screen: {:?}", "label:/Capacity Near limit/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CW_K".into(), "QV0S0".into()), ("CW_NEAR".into(), "QV1S0".into()), ("CW_OF".into(), "QV2S0 {used} {limit}".into()), ("CW_PARTS".into(), "QV3S0".into()), ("CW_PART_NAMES".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("CW_PERCENT".into(), "QV5S0 {value}".into()), ("CW_ROOM".into(), "QV6S0".into()), ("CW_STATE".into(), "QV7S0".into()), ("CW_TITLE".into(), "QV8S0".into()), ("CW_TOKENS".into(), "QV9S0".into()), ("CW_USED".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(context_window_meter().used(170000.0).limit(200000.0).sizes(vec![4.0, 12.0, 140.0, 14.0]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(context_window_meter().used(170000.0).limit(200000.0).sizes(vec![4.0, 12.0, 140.0, 14.0]))))
}

#[test]
fn context_window_meter_overrides_copy() {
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
