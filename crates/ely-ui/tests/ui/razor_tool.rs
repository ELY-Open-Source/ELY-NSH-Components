//! 1394 RazorTool: generated from compose; renders and answers its checks.

use ely_nsh_video::{razor_tool};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(razor_tool().peaks(vec![0.3, 0.9, 0.5]).cuts(vec![0.25, 0.5]).duration(12.0).on_arm(move |v: &bool| said.set(format!("arm {v}").into())))))
}

#[test]
fn razor_tool_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RAZOR").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:arm true").unwrap(), "missing {}; on screen: {:?}", "text:said:arm true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RZ_ACTION".into(), "QV0S0".into()), ("RZ_COUNT".into(), "QV1S0 {n}".into()), ("RZ_LANE".into(), "QV2S0".into()), ("RZ_SHORTCUT".into(), "QV3S0".into()), ("RZ_SNAPS".into(), "QV4S0 | QV4S1".into()), ("RZ_TOOL".into(), "QV5S0".into()), ("RZ_WORDS".into(), "QV6S0 {n} | QV6S1 {n} | QV6S2 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(razor_tool().peaks(vec![0.3, 0.9, 0.5]).cuts(vec![0.25, 0.5]).duration(12.0).on_arm(move |v: &bool| said.set(format!("arm {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(razor_tool().peaks(vec![0.3, 0.9, 0.5]).cuts(vec![0.25, 0.5]).duration(12.0).on_arm(move |v: &bool| said.set(format!("arm {v}").into())))))
}

#[test]
fn razor_tool_overrides_copy() {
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
