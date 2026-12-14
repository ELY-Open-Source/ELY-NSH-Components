//! 1281 SignatureTrack: generated from compose; renders and answers its checks.

use ely_nsh_audio::{signature_track};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(signature_track().meters(vec!["4/4".into(), "7/8".into()]).bars(vec![1, 17]).changes(vec![0, 1]).tempo(120.0).on_select(move |i: &u32| said.set(format!("change {i}").into())))))
}

#[test]
fn signature_track_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:17").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:change 1").unwrap(), "missing {}; on screen: {:?}", "text:said:change 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SG_CLICK".into(), "QV0S0".into()), ("SG_COLUMNS".into(), "QV1S0 | QV1S1".into()), ("SG_EMPTY".into(), "QV2S0".into()), ("SG_TABLE".into(), "QV3S0".into()), ("SG_WORDS".into(), "QV4S0 | QV4S1 | QV4S2 {value} | QV4S3 {beat} {total}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(signature_track().meters(vec!["4/4".into(), "7/8".into()]).bars(vec![1, 17]).changes(vec![0, 1]).tempo(120.0).on_select(move |i: &u32| said.set(format!("change {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(signature_track().meters(vec!["4/4".into(), "7/8".into()]).bars(vec![1, 17]).changes(vec![0, 1]).tempo(120.0).on_select(move |i: &u32| said.set(format!("change {i}").into())))))
}

#[test]
fn signature_track_overrides_copy() {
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
