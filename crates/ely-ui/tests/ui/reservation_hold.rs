//! 1776 ReservationHold: generated from compose; renders and answers its checks.

use ely_nsh_travel::{reservation_hold};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(reservation_hold().vehicle("Bike 4471").on_extend(move || said.set("extend".into())))))
}

#[test]
fn reservation_hold_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:EXTEND").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:extend").unwrap(), "missing {}; on screen: {:?}", "text:said:extend", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RH_CANCEL".into(), "QV0S0".into()), ("RH_CANCELLED".into(), "QV1S0".into()), ("RH_EXPIRED".into(), "QV2S0".into()), ("RH_EXTEND".into(), "QV3S0".into()), ("RH_LEFT".into(), "QV4S0".into()), ("RH_NO".into(), "QV5S0".into()), ("RH_SURE".into(), "QV6S0".into()), ("RH_TITLE".into(), "QV7S0".into()), ("RH_UNITS".into(), "QV8S0 | QV8S1 | QV8S2 | QV8S3".into()), ("RH_YES".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_travel::copy::register();
    ely_nsh_base::copy::set("travel", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(reservation_hold().vehicle("Bike 4471").on_extend(move || said.set("extend".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_travel::copy::register(); ely_nsh_base::copy::set("travel", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(reservation_hold().vehicle("Bike 4471").on_extend(move || said.set("extend".into())))))
}

#[test]
fn reservation_hold_overrides_copy() {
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
