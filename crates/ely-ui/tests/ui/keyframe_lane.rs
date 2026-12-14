//! 1397 KeyframeLane: generated from compose; renders and answers its checks.

use ely_nsh_video::{keyframe_lane};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(keyframe_lane().parameters(vec!["Opacity".into(), "Scale".into()]).values(vec![0.0, 100.0]).times(vec!["00:00".into(), "00:02".into()]).on_key(move |k: &u32| said.set(format!("key {k}").into())))))
}

#[test]
fn keyframe_lane_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:key 2").unwrap(), "missing {}; on screen: {:?}", "text:said:key 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("KL_CHECKED".into(), "QV0S0 {item}".into()), ("KL_KEYS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("KL_KEYS_LABEL".into(), "QV2S0".into()), ("KL_PARAMETER".into(), "QV3S0".into()), ("KL_PICK".into(), "QV4S0".into()), ("KL_UNIT".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(keyframe_lane().parameters(vec!["Opacity".into(), "Scale".into()]).values(vec![0.0, 100.0]).times(vec!["00:00".into(), "00:02".into()]).on_key(move |k: &u32| said.set(format!("key {k}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(keyframe_lane().parameters(vec!["Opacity".into(), "Scale".into()]).values(vec![0.0, 100.0]).times(vec!["00:00".into(), "00:02".into()]).on_key(move |k: &u32| said.set(format!("key {k}").into())))))
}

#[test]
fn keyframe_lane_overrides_copy() {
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
