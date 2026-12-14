//! 0814 KpiWallboard: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{kpi_wallboard};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(kpi_wallboard().names(vec!["ORDERS SHIPPED".into()]).values(vec!["4 812".into()]).deltas(vec!["+6%".into()]).time(36000)))
}

#[test]
fn kpi_wallboard_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:4 812").unwrap(), "missing {}; on screen: {:?}", "text:4 812", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("KW_CLOCK".into(), "QV0S0".into()), ("KW_DOWN".into(), "QV1S0 {delta}".into()), ("KW_LAMPS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("KW_MODES".into(), "QV3S0 | QV3S1".into()), ("KW_PERIOD".into(), "QV4S0".into()), ("KW_STATUS".into(), "QV5S0".into()), ("KW_STATUS_NAMES".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("KW_UP".into(), "QV7S0 {delta}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(kpi_wallboard().names(vec!["ORDERS SHIPPED".into()]).values(vec!["4 812".into()]).deltas(vec!["+6%".into()]).time(36000)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(kpi_wallboard().names(vec!["ORDERS SHIPPED".into()]).values(vec!["4 812".into()]).deltas(vec!["+6%".into()]).time(36000)))
}

#[test]
fn kpi_wallboard_overrides_copy() {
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
