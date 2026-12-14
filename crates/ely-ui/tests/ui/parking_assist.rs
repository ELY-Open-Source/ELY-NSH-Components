//! 1690 ParkingAssist: generated from compose; renders and answers its checks.

use ely_nsh_car::{parking_assist};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(parking_assist().front(0.2).rear(0.9).nearest(25.0))))
}

#[test]
fn parking_assist_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Stop now").unwrap(), "missing {}; on screen: {:?}", "text:Stop now", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PA_FRONT".into(), "QV0S0".into()), ("PA_GO".into(), "QV1S0".into()), ("PA_NEAREST".into(), "QV2S0".into()), ("PA_PERCENT".into(), "QV3S0 {value}".into()), ("PA_REAR".into(), "QV4S0".into()), ("PA_STOP".into(), "QV5S0".into()), ("PA_TAG".into(), "QV6S0".into()), ("PA_UNIT".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_car::copy::register();
    ely_nsh_base::copy::set("car", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(parking_assist().front(0.2).rear(0.9).nearest(25.0))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_car::copy::register(); ely_nsh_base::copy::set("car", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(parking_assist().front(0.2).rear(0.9).nearest(25.0))))
}

#[test]
fn parking_assist_overrides_copy() {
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
