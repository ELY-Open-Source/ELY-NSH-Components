//! 1510 LockControl: generated from compose; renders and answers its checks.

use ely_nsh_home::{lock_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lock_control().name("Front door").checked(true).battery(0.8))))
}

#[test]
fn lock_control_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:HOLD TO UNLOCK").unwrap(), "missing {}; on screen: {:?}", "text:HOLD TO UNLOCK", app.screen().texts());
    assert!(app.screen().matches("label:/front door/i").unwrap(), "missing {}; on screen: {:?}", "label:/front door/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LK_BATTERY".into(), "QV0S0".into()), ("LK_BATTERY_WORDS".into(), "QV1S0 | QV1S1 | QV1S2 {value}".into()), ("LK_LOCK".into(), "QV2S0".into()), ("LK_LOCKED".into(), "QV3S0".into()), ("LK_OPEN".into(), "QV4S0".into()), ("LK_UNLOCK".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_home::copy::register();
    ely_nsh_base::copy::set("home", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lock_control().name("Front door").checked(true).battery(0.8))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_home::copy::register(); ely_nsh_base::copy::set("home", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lock_control().name("Front door").checked(true).battery(0.8))))
}

#[test]
fn lock_control_overrides_copy() {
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
