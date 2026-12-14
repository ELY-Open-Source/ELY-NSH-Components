//! 1707 Supercharge: generated from compose; renders and answers its checks.

use ely_nsh_car::{supercharge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(supercharge().charge(46.0).power("212").figures(vec!["31 kWh".into(), "£14.20".into()]))))
}

#[test]
fn supercharge_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/31 kWh/i").unwrap(), "missing {}; on screen: {:?}", "text:/31 kWh/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SC_CHARGE".into(), "QV0S0".into()), ("SC_ITEMS".into(), "QV1S0 | QV1S1".into()), ("SC_PERCENT".into(), "QV2S0 {value}".into()), ("SC_POWER".into(), "QV3S0".into()), ("SC_SESSION".into(), "QV4S0".into()), ("SC_UNIT".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_car::copy::register();
    ely_nsh_base::copy::set("car", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(supercharge().charge(46.0).power("212").figures(vec!["31 kWh".into(), "£14.20".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_car::copy::register(); ely_nsh_base::copy::set("car", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(supercharge().charge(46.0).power("212").figures(vec!["31 kWh".into(), "£14.20".into()]))))
}

#[test]
fn supercharge_overrides_copy() {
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
