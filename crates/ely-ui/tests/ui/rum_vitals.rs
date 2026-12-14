//! 1215 RumVitals: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{rum_vitals};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(rum_vitals().vitals(vec![2100.0, 350.0, 0.3]).previous(vec![2300.0, 300.0, 0.2]).pages(vec!["/".into()]).samples(vec![vec![1800.0, 2400.0, 3000.0]]))))
}

#[test]
fn rum_vitals_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:GOOD").unwrap(), "missing {}; on screen: {:?}", "text:GOOD", app.screen().texts());
    assert!(app.screen().matches("text:POOR").unwrap(), "missing {}; on screen: {:?}", "text:POOR", app.screen().texts());
    assert!(app.screen().matches("text:-200").unwrap(), "missing {}; on screen: {:?}", "text:-200", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RV_DOWN".into(), "QV0S0 {delta}".into()), ("RV_LABEL".into(), "QV1S0".into()), ("RV_NAMES".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("RV_RATINGS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("RV_UNIT".into(), "QV4S0".into()), ("RV_UP".into(), "QV5S0 {delta}".into()), ("RV_VALUES".into(), "QV6S0 {n} | QV6S1 {n} | QV6S2 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(rum_vitals().vitals(vec![2100.0, 350.0, 0.3]).previous(vec![2300.0, 300.0, 0.2]).pages(vec!["/".into()]).samples(vec![vec![1800.0, 2400.0, 3000.0]]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(rum_vitals().vitals(vec![2100.0, 350.0, 0.3]).previous(vec![2300.0, 300.0, 0.2]).pages(vec!["/".into()]).samples(vec![vec![1800.0, 2400.0, 3000.0]]))))
}

#[test]
fn rum_vitals_overrides_copy() {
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
