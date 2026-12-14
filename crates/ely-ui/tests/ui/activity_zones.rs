//! 1552 ActivityZones: generated from compose; renders and answers its checks.

use ely_nsh_home::{activity_zones};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(activity_zones().src("asset:/gallery/assets/panel.png").zone(vec![0.1, 0.2, 0.5, 0.5]).on_sensitivity(move |i: &u32| said.set(format!("level {i}").into())))))
}

#[test]
fn activity_zones_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:HIGH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:level 2").unwrap(), "missing {}; on screen: {:?}", "text:said:level 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AZ_ASPECTS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("AZ_LEVELS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("AZ_SENSITIVITY".into(), "QV2S0".into()), ("AZ_SHAPE".into(), "QV3S0".into()), ("AZ_WORDS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 | QV4S5 | QV4S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_home::copy::register();
    ely_nsh_base::copy::set("home", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(activity_zones().src("asset:/gallery/assets/panel.png").zone(vec![0.1, 0.2, 0.5, 0.5]).on_sensitivity(move |i: &u32| said.set(format!("level {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_home::copy::register(); ely_nsh_base::copy::set("home", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(activity_zones().src("asset:/gallery/assets/panel.png").zone(vec![0.1, 0.2, 0.5, 0.5]).on_sensitivity(move |i: &u32| said.set(format!("level {i}").into())))))
}

#[test]
fn activity_zones_overrides_copy() {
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
