//! 2181 BuildTargetPicker: generated from compose; renders and answers its checks.

use ely_nsh_game::{BuildTargetPickerEvent, build_target_picker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(build_target_picker().on_build(move |e: &BuildTargetPickerEvent| { let BuildTargetPickerEvent::Build(p, c) = e; said.set(format!("build {} {c}", p.len()).into()) }))))
}

#[test]
fn build_target_picker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:IOS").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:/1/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:build 1 0").unwrap(), "missing {}; on screen: {:?}", "text:said:build 1 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BT_BUILD".into(), "QV0S0 {n}".into()), ("BT_CONFIG".into(), "QV1S0".into()), ("BT_CONFIGS".into(), "QV2S0 | QV2S1".into()), ("BT_NEEDS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4 | QV3S5".into()), ("BT_PLATFORMS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 | QV4S5".into()), ("BT_TARGETS".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(build_target_picker().on_build(move |e: &BuildTargetPickerEvent| { let BuildTargetPickerEvent::Build(p, c) = e; said.set(format!("build {} {c}", p.len()).into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(build_target_picker().on_build(move |e: &BuildTargetPickerEvent| { let BuildTargetPickerEvent::Build(p, c) = e; said.set(format!("build {} {c}", p.len()).into()) }))))
}

#[test]
fn build_target_picker_overrides_copy() {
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
