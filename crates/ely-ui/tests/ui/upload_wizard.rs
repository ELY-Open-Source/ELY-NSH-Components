//! 2014 UploadWizard: generated from compose; renders and answers its checks.

use ely_nsh_media::{upload_wizard};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(upload_wizard().file("cut.mp4").on_step(move |i: &u32| said.set(format!("step {i}").into())))))
}

#[test]
fn upload_wizard_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:step 1").unwrap(), "missing {}; on screen: {:?}", "text:said:step 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("UW_AUDIENCE".into(), "QV0S0".into()), ("UW_AUDIENCES".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("UW_BACK".into(), "QV2S0".into()), ("UW_DROP".into(), "QV3S0".into()), ("UW_DROP_WORDS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 {n} | QV4S5".into()), ("UW_NEXT".into(), "QV5S0".into()), ("UW_PUBLISH".into(), "QV6S0".into()), ("UW_REVIEW".into(), "QV7S0".into()), ("UW_STEP".into(), "QV8S0 {n} {total} {name}".into()), ("UW_STEPS".into(), "QV9S0 | QV9S1 | QV9S2 | QV9S3".into()), ("UW_TERMS".into(), "QV10S0 | QV10S1 | QV10S2".into()), ("UW_TITLE".into(), "QV11S0".into()), ("UW_TYPES".into(), "QV12S0 | QV12S1 | QV12S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(upload_wizard().file("cut.mp4").on_step(move |i: &u32| said.set(format!("step {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(upload_wizard().file("cut.mp4").on_step(move |i: &u32| said.set(format!("step {i}").into())))))
}

#[test]
fn upload_wizard_overrides_copy() {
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
