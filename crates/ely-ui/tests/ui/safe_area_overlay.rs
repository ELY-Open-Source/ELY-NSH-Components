//! 1401 SafeAreaOverlay: generated from compose; renders and answers its checks.

use ely_nsh_video::{safe_area_overlay};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(safe_area_overlay().ratio(1.78).on_show(move |i: &u32| said.set(format!("show {i}").into())))))
}

#[test]
fn safe_area_overlay_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ACTION SAFE").unwrap(), "missing {}; on screen: {:?}", "text:ACTION SAFE", app.screen().texts());
    app.press("text:NONE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:show 3").unwrap(), "missing {}; on screen: {:?}", "text:said:show 3", app.screen().texts());
    assert!(!app.screen().matches("text:ACTION SAFE").unwrap(), "still shows {}; on screen: {:?}", "text:ACTION SAFE", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SA_ACTION".into(), "QV0S0".into()), ("SA_CHOICES".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("SA_PICTURE".into(), "QV2S0".into()), ("SA_RATIO".into(), "QV3S0".into()), ("SA_SHOW".into(), "QV4S0".into()), ("SA_TITLE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(safe_area_overlay().ratio(1.78).on_show(move |i: &u32| said.set(format!("show {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(safe_area_overlay().ratio(1.78).on_show(move |i: &u32| said.set(format!("show {i}").into())))))
}

#[test]
fn safe_area_overlay_overrides_copy() {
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
