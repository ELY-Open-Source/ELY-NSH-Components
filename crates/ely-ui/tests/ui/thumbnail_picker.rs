//! 2015 ThumbnailPicker: generated from compose; renders and answers its checks.

use ely_nsh_media::{thumbnail_picker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(thumbnail_picker().frames(vec!["a.png".into(), "b.png".into()]).on_pick(move |i: &u32| said.set(format!("pick {i}").into())))))
}

#[test]
fn thumbnail_picker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/2/ >> nth=0").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pick 1").unwrap(), "missing {}; on screen: {:?}", "text:said:pick 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TP_CHOSEN".into(), "QV0S0 {label}".into()), ("TP_CUSTOM".into(), "QV1S0".into()), ("TP_FRAME".into(), "QV2S0 {n}".into()), ("TP_TITLE".into(), "QV3S0".into()), ("TP_UPLOAD_WORDS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 | QV4S5".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(thumbnail_picker().frames(vec!["a.png".into(), "b.png".into()]).on_pick(move |i: &u32| said.set(format!("pick {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(thumbnail_picker().frames(vec!["a.png".into(), "b.png".into()]).on_pick(move |i: &u32| said.set(format!("pick {i}").into())))))
}

#[test]
fn thumbnail_picker_overrides_copy() {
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
