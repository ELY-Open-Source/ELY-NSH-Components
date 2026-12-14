//! 2071 HealthBar: generated from compose; renders and answers its checks.

use ely_nsh_game::{HealthBarVariant, health_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(view().child(health_bar().value(20.0).max(100.0)).child(health_bar().value(80.0).max(100.0).variant(HealthBarVariant::Mana)))))
}

#[test]
fn health_bar_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Health").unwrap(), "missing {}; on screen: {:?}", "label:Health", app.screen().texts());
    assert!(app.screen().matches("label:Mana").unwrap(), "missing {}; on screen: {:?}", "label:Mana", app.screen().texts());
    assert!(app.screen().matches("text:Critical level").unwrap(), "missing {}; on screen: {:?}", "text:Critical level", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("HB_HEALTH".into(), "QV0S0".into()), ("HB_LOW".into(), "QV1S0".into()), ("HB_MANA".into(), "QV2S0".into()), ("HB_READOUT".into(), "QV3S0 {value} {max}".into()), ("HB_STAMINA".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(view().child(health_bar().value(20.0).max(100.0)).child(health_bar().value(80.0).max(100.0).variant(HealthBarVariant::Mana)))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(view().child(health_bar().value(20.0).max(100.0)).child(health_bar().value(80.0).max(100.0).variant(HealthBarVariant::Mana)))))
}

#[test]
fn health_bar_overrides_copy() {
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
