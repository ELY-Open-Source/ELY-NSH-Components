//! 1918 SlowModeIndicator: generated from compose; renders and answers its checks.

use ely_nsh_social::{slow_mode_indicator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(slow_mode_indicator().interval(30).remaining(12.0))))
}

#[test]
fn slow_mode_indicator_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/30/").unwrap(), "missing {}; on screen: {:?}", "text:/30/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SM_LABEL".into(), "QV0S0".into()), ("SM_LEFT".into(), "QV1S0 {value}".into()), ("SM_NEXT".into(), "QV2S0".into()), ("SM_RATE".into(), "QV3S0 {n}".into()), ("SM_READY".into(), "QV4S0".into()), ("SM_WAIT".into(), "QV5S0".into()), ("SM_WHY".into(), "QV6S0".into()), ("SM_WHY_TEXT".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(slow_mode_indicator().interval(30).remaining(12.0))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(slow_mode_indicator().interval(30).remaining(12.0))))
}

#[test]
fn slow_mode_indicator_overrides_copy() {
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
