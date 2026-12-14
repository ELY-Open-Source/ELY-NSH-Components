//! 1304 GainStaging: generated from compose; renders and answers its checks.

use ely_nsh_audio::{gain_staging};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(gain_staging().stages(vec!["Input".into(), "EQ".into()]).inputs(vec![-18.0, -12.0]).outputs(vec![-12.0, -2.0]).ceiling(-6.0).on_select(move |i: &u32| said.set(format!("stage {i}").into())))))
}

#[test]
fn gain_staging_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:STAGE CLIPPING").unwrap(), "missing {}; on screen: {:?}", "text:STAGE CLIPPING", app.screen().texts());
    app.press("text:/^EQ$/i >> nth=0").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:stage 1").unwrap(), "missing {}; on screen: {:?}", "text:said:stage 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GN_CLEAN".into(), "QV0S0".into()), ("GN_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("GN_EMPTY".into(), "QV2S0".into()), ("GN_HOT".into(), "QV3S0".into()), ("GN_HOT_BODY".into(), "QV4S0 {stage}".into()), ("GN_METERS".into(), "QV5S0".into()), ("GN_METER_WORDS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 {value}".into()), ("GN_TABLE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(gain_staging().stages(vec!["Input".into(), "EQ".into()]).inputs(vec![-18.0, -12.0]).outputs(vec![-12.0, -2.0]).ceiling(-6.0).on_select(move |i: &u32| said.set(format!("stage {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(gain_staging().stages(vec!["Input".into(), "EQ".into()]).inputs(vec![-18.0, -12.0]).outputs(vec![-12.0, -2.0]).ceiling(-6.0).on_select(move |i: &u32| said.set(format!("stage {i}").into())))))
}

#[test]
fn gain_staging_overrides_copy() {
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
