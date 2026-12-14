//! 2251 VisionInspection: generated from compose; renders and answers its checks.

use ely_nsh_industry::{vision_inspection};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vision_inspection().score(97.2).threshold(95.0))))
}

#[test]
fn vision_inspection_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Match score 97\\.2/").unwrap(), "missing {}; on screen: {:?}", "label:/Match score 97\\.2/", app.screen().texts());
    assert!(app.screen().matches("label:/Inspection Pass/").unwrap(), "missing {}; on screen: {:?}", "label:/Inspection Pass/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VI_FAIL".into(), "QV0S0".into()), ("VI_PASS".into(), "QV1S0".into()), ("VI_RESULT".into(), "QV2S0".into()), ("VI_SCORE".into(), "QV3S0".into()), ("VI_SIDES".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("VI_THRESHOLD".into(), "QV5S0 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vision_inspection().score(97.2).threshold(95.0))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vision_inspection().score(97.2).threshold(95.0))))
}

#[test]
fn vision_inspection_overrides_copy() {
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
