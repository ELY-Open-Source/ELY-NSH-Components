//! 2323 SoilingLoss: generated from compose; renders and answers its checks.

use ely_nsh_energy::{soiling_loss};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(soiling_loss().lost("38.2 MWh").on_clean(move || said.set("clean".into())))))
}

#[test]
fn soiling_loss_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:38.2 MWh").unwrap(), "missing {}; on screen: {:?}", "text:38.2 MWh", app.screen().texts());
    app.press("text:SCHEDULE WASH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:clean").unwrap(), "missing {}; on screen: {:?}", "text:said:clean", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SO_CLEAN".into(), "QV0S0".into()), ("SO_DOWN".into(), "QV1S0 {delta}".into()), ("SO_LOST".into(), "QV2S0".into()), ("SO_PERCENT".into(), "QV3S0".into()), ("SO_PERIOD".into(), "QV4S0".into()), ("SO_SERIES".into(), "QV5S0".into()), ("SO_TITLE".into(), "QV6S0".into()), ("SO_UP".into(), "QV7S0 {delta}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(soiling_loss().lost("38.2 MWh").on_clean(move || said.set("clean".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(soiling_loss().lost("38.2 MWh").on_clean(move || said.set("clean".into())))))
}

#[test]
fn soiling_loss_overrides_copy() {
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
