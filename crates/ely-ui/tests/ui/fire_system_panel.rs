//! 2277 FireSystemPanel: generated from compose; renders and answers its checks.

use ely_nsh_industry::{fire_system_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fire_system_panel().zones(vec!["Z1 Store".into(), "Z2 Office".into()]).fire(vec![0]).events(vec!["FIRE Z1".into(), "10:42".into()]).on_key(move |i: &u32| said.set(format!("key {i}").into())))))
}

#[test]
fn fire_system_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Z1 Store Fire/").unwrap(), "missing {}; on screen: {:?}", "label:/Z1 Store Fire/", app.screen().texts());
    app.press("text:SILENCE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:key 0").unwrap(), "missing {}; on screen: {:?}", "text:said:key 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FS_DISPLAY".into(), "QV0S0".into()), ("FS_FIRE".into(), "QV1S0".into()), ("FS_KEYS".into(), "QV2S0".into()), ("FS_KEY_NAMES".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("FS_NORMAL".into(), "QV4S0".into()), ("FS_WORDS".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fire_system_panel().zones(vec!["Z1 Store".into(), "Z2 Office".into()]).fire(vec![0]).events(vec!["FIRE Z1".into(), "10:42".into()]).on_key(move |i: &u32| said.set(format!("key {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fire_system_panel().zones(vec!["Z1 Store".into(), "Z2 Office".into()]).fire(vec![0]).events(vec!["FIRE Z1".into(), "10:42".into()]).on_key(move |i: &u32| said.set(format!("key {i}").into())))))
}

#[test]
fn fire_system_panel_overrides_copy() {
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
