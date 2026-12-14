//! 2004 ClipShare: generated from compose; renders and answers its checks.

use ely_nsh_media::{clip_share};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(clip_share().length(600.0).link("ely.to/c").on_share(move |i: &u32| said.set(format!("share {i}").into())))))
}

#[test]
fn clip_share_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SHARE CLIP").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:EMAIL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:share 1").unwrap(), "missing {}; on screen: {:?}", "text:said:share 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CS_SHARE".into(), "QV0S0".into()), ("CS_SHEET_WORDS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4 | QV1S5".into()), ("CS_SPAN".into(), "QV2S0 {start} {length}".into()), ("CS_TARGETS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4 | QV3S5".into()), ("CS_TITLE".into(), "QV4S0".into()), ("CS_WAVE".into(), "QV5S0".into()), ("CS_WAVE_WORDS".into(), "QV6S0 {time} | QV6S1 {start} {end} | QV6S2 | QV6S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(clip_share().length(600.0).link("ely.to/c").on_share(move |i: &u32| said.set(format!("share {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(clip_share().length(600.0).link("ely.to/c").on_share(move |i: &u32| said.set(format!("share {i}").into())))))
}

#[test]
fn clip_share_overrides_copy() {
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
