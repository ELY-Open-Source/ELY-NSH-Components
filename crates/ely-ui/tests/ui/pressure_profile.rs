//! 2400 PressureProfile: generated from compose; renders and answers its checks.

use ely_nsh_energy::{pressure_profile};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pressure_profile().posts(vec!["0".into()]).operating(vec![72.0]).allowed(vec![70.0]))))
}

#[test]
fn pressure_profile_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/MAOP exceeded Over MAOP/i").unwrap(), "missing {}; on screen: {:?}", "label:/MAOP exceeded Over MAOP/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PF_BAR".into(), "QV0S0".into()), ("PF_NO".into(), "QV1S0".into()), ("PF_OVER".into(), "QV2S0".into()), ("PF_SERIES".into(), "QV3S0 | QV3S1".into()), ("PF_TITLE".into(), "QV4S0".into()), ("PF_YES".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pressure_profile().posts(vec!["0".into()]).operating(vec![72.0]).allowed(vec![70.0]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pressure_profile().posts(vec!["0".into()]).operating(vec![72.0]).allowed(vec![70.0]))))
}

#[test]
fn pressure_profile_overrides_copy() {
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
