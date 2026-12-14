//! 2555 InterruptButton: generated from compose; renders and answers its checks.

use ely_nsh_ai::{interrupt_button};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(interrupt_button().running(true).elapsed(12.4))))
}

#[test]
fn interrupt_button_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Agent state Running/i").unwrap(), "missing {}; on screen: {:?}", "label:/Agent state Running/i", app.screen().texts());
    assert!(app.screen().matches("text:12.4").unwrap(), "missing {}; on screen: {:?}", "text:12.4", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IB_ELAPSED".into(), "QV0S0".into()), ("IB_HOLD".into(), "QV1S0".into()), ("IB_IDLE".into(), "QV2S0".into()), ("IB_KEYS".into(), "QV3S0".into()), ("IB_RUNNING".into(), "QV4S0".into()), ("IB_SECONDS".into(), "QV5S0".into()), ("IB_STATE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(interrupt_button().running(true).elapsed(12.4))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(interrupt_button().running(true).elapsed(12.4))))
}

#[test]
fn interrupt_button_overrides_copy() {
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
