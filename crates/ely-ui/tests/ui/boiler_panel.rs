//! 2283 BoilerPanel: generated from compose; renders and answers its checks.

use ely_nsh_industry::{boiler_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(boiler_panel().level(0.55).pressure(41.2).firing(60.0).lit(true))))
}

#[test]
fn boiler_panel_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Drum pressure 41\\.2/").unwrap(), "missing {}; on screen: {:?}", "label:/Drum pressure 41\\.2/", app.screen().texts());
    assert!(app.screen().matches("label:/Flame Proven/").unwrap(), "missing {}; on screen: {:?}", "label:/Flame Proven/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BO_BAR".into(), "QV0S0".into()), ("BO_FIRING".into(), "QV1S0".into()), ("BO_FLAME".into(), "QV2S0".into()), ("BO_LEVEL".into(), "QV3S0".into()), ("BO_OUT".into(), "QV4S0".into()), ("BO_PRESSURE".into(), "QV5S0".into()), ("BO_PROVEN".into(), "QV6S0".into()), ("BO_READOUT".into(), "QV7S0 {value}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(boiler_panel().level(0.55).pressure(41.2).firing(60.0).lit(true))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(boiler_panel().level(0.55).pressure(41.2).firing(60.0).lit(true))))
}

#[test]
fn boiler_panel_overrides_copy() {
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
