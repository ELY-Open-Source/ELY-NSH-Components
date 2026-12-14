//! 2411 LngTerminal: generated from compose; renders and answers its checks.

use ely_nsh_energy::{lng_terminal};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lng_terminal().tanks(vec!["T-1".into()]).levels(vec![64.0]).ship("Arctic Dawn").unloaded(40.0))))
}

#[test]
fn lng_terminal_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Arctic Dawn/i").unwrap(), "missing {}; on screen: {:?}", "label:/Arctic Dawn/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LN_FORMAT".into(), "QV0S0 {value}".into()), ("LN_MARKS".into(), "QV1S0 | QV1S1".into()), ("LN_PERCENT".into(), "QV2S0".into()), ("LN_SENDOUT".into(), "QV3S0".into()), ("LN_TITLE".into(), "QV4S0".into()), ("LN_UNIT".into(), "QV5S0".into()), ("LN_UNLOADING".into(), "QV6S0 {ship}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lng_terminal().tanks(vec!["T-1".into()]).levels(vec![64.0]).ship("Arctic Dawn").unloaded(40.0))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lng_terminal().tanks(vec!["T-1".into()]).levels(vec![64.0]).ship("Arctic Dawn").unloaded(40.0))))
}

#[test]
fn lng_terminal_overrides_copy() {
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
