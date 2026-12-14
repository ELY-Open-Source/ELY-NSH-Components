//! 0809 SpaceUtilization: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{space_utilization};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(space_utilization().uses(vec!["STORAGE".into(), "STAGING".into()]).areas(vec![8000.0, 1200.0]).filled(81.0)))
}

#[test]
fn space_utilization_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:STAGING").unwrap(), "missing {}; on screen: {:?}", "text:STAGING", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SU_FILLED".into(), "QV0S0".into()), ("SU_FORMAT".into(), "QV1S0 {value}".into()), ("SU_MAP".into(), "QV2S0".into()), ("SU_UNIT".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(space_utilization().uses(vec!["STORAGE".into(), "STAGING".into()]).areas(vec![8000.0, 1200.0]).filled(81.0)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(space_utilization().uses(vec!["STORAGE".into(), "STAGING".into()]).areas(vec![8000.0, 1200.0]).filled(81.0)))
}

#[test]
fn space_utilization_overrides_copy() {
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
