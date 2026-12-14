//! 1308 ReferenceTrack: generated from compose; renders and answers its checks.

use ely_nsh_audio::{reference_track};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(reference_track().references(vec!["Song A".into()]).peaks(vec![0.4, 0.9]).duration(180.0).gap(2.5).on_listen(move |i: &u32| said.set(format!("listen {i}").into())))))
}

#[test]
fn reference_track_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/\\+2.5/").unwrap(), "missing {}; on screen: {:?}", "text:/\\+2.5/", app.screen().texts());
    app.press("text:REFERENCE >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:listen 1").unwrap(), "missing {}; on screen: {:?}", "text:said:listen 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RT_CHECKED".into(), "QV0S0 {item}".into()), ("RT_GAP".into(), "QV1S0 {n}".into()), ("RT_LISTEN".into(), "QV2S0".into()), ("RT_MATCH".into(), "QV3S0".into()), ("RT_PICK".into(), "QV4S0".into()), ("RT_REFERENCE".into(), "QV5S0".into()), ("RT_SIDES".into(), "QV6S0 | QV6S1".into()), ("RT_WORDS".into(), "QV7S0 {time} | QV7S1 {start} {end} | QV7S2 | QV7S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(reference_track().references(vec!["Song A".into()]).peaks(vec![0.4, 0.9]).duration(180.0).gap(2.5).on_listen(move |i: &u32| said.set(format!("listen {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(reference_track().references(vec!["Song A".into()]).peaks(vec![0.4, 0.9]).duration(180.0).gap(2.5).on_listen(move |i: &u32| said.set(format!("listen {i}").into())))))
}

#[test]
fn reference_track_overrides_copy() {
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
