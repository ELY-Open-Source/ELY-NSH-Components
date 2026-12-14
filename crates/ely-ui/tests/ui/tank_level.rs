//! 2186 TankLevel: generated from compose; renders and answers its checks.

use ely_nsh_industry::{tank_level};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tank_level().name("T-101").level(92.0).capacity(100.0).high(0.9).low(0.1).unit("m³"))))
}

#[test]
fn tank_level_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:T-101").unwrap(), "missing {}; on screen: {:?}", "text:T-101", app.screen().texts());
    assert!(app.screen().matches("label:/High level Alarm/").unwrap(), "missing {}; on screen: {:?}", "label:/High level Alarm/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TL_ALARM".into(), "QV0S0".into()), ("TL_CLEAR".into(), "QV1S0".into()), ("TL_HELD".into(), "QV2S0 {n} {max} {unit}".into()), ("TL_HIGH".into(), "QV3S0".into()), ("TL_LOW".into(), "QV4S0".into()), ("TL_READOUT".into(), "QV5S0 {value}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tank_level().name("T-101").level(92.0).capacity(100.0).high(0.9).low(0.1).unit("m³"))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tank_level().name("T-101").level(92.0).capacity(100.0).high(0.9).low(0.1).unit("m³"))))
}

#[test]
fn tank_level_overrides_copy() {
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
