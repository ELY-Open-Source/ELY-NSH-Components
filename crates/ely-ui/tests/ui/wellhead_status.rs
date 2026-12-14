//! 2394 WellheadStatus: generated from compose; renders and answers its checks.

use ely_nsh_energy::{wellhead_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(wellhead_status().well("W-17").pressures(vec!["1840 psi".into()]).flowing(vec![0]))))
}

#[test]
fn wellhead_status_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1840 psi").unwrap(), "missing {}; on screen: {:?}", "text:1840 psi", app.screen().texts());
    assert!(app.screen().matches("label:/Master Open/i").unwrap(), "missing {}; on screen: {:?}", "label:/Master Open/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WH_CHOKE".into(), "QV0S0".into()), ("WH_CHOKES".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4".into()), ("WH_META".into(), "QV2S0".into()), ("WH_OPEN".into(), "QV3S0".into()), ("WH_SHUT".into(), "QV4S0".into()), ("WH_SHUT_IN".into(), "QV5S0".into()), ("WH_TERMS".into(), "QV6S0 | QV6S1".into()), ("WH_VALVES".into(), "QV7S0 | QV7S1 | QV7S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(wellhead_status().well("W-17").pressures(vec!["1840 psi".into()]).flowing(vec![0]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(wellhead_status().well("W-17").pressures(vec!["1840 psi".into()]).flowing(vec![0]))))
}

#[test]
fn wellhead_status_overrides_copy() {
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
