//! 2441 CctvWall: generated from compose; renders and answers its checks.

use ely_nsh_gov::{cctv_wall};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cctv_wall().cameras(vec!["Gate 1".into(), "Square".into()]).sources(vec!["".into(), "".into()]))))
}

#[test]
fn cctv_wall_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Gate 1$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Gate 1$/i", app.screen().texts());
    app.press("text:3X3").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/^Square$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Square$/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CC_LAYOUT".into(), "QV0S0".into()), ("CC_LAYOUTS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("CC_WALL".into(), "QV2S0".into()), ("CC_WORDS".into(), "QV3S0 {name} | QV3S1 {name} | QV3S2 | QV3S3 | QV3S4 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cctv_wall().cameras(vec!["Gate 1".into(), "Square".into()]).sources(vec!["".into(), "".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cctv_wall().cameras(vec!["Gate 1".into(), "Square".into()]).sources(vec!["".into(), "".into()]))))
}

#[test]
fn cctv_wall_overrides_copy() {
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
