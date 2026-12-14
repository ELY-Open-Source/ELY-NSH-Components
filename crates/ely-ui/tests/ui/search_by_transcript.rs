//! 1436 SearchByTranscript: generated from compose; renders and answers its checks.

use ely_nsh_video::{search_by_transcript};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(search_by_transcript().lines(vec!["The tide comes in at six.".into(), "We left before dawn.".into()]).times(vec!["00:01:12".into(), "00:02:40".into()]).on_jump(move |i: &u32| said.set(format!("jump {i}").into())))))
}

#[test]
fn search_by_transcript_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:00:02:40").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:jump 1").unwrap(), "missing {}; on screen: {:?}", "text:said:jump 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ST_CLEAR".into(), "QV0S0".into()), ("ST_NOTE".into(), "QV1S0".into()), ("ST_PLACEHOLDER".into(), "QV2S0".into()), ("ST_SEARCH".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(search_by_transcript().lines(vec!["The tide comes in at six.".into(), "We left before dawn.".into()]).times(vec!["00:01:12".into(), "00:02:40".into()]).on_jump(move |i: &u32| said.set(format!("jump {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(search_by_transcript().lines(vec!["The tide comes in at six.".into(), "We left before dawn.".into()]).times(vec!["00:01:12".into(), "00:02:40".into()]).on_jump(move |i: &u32| said.set(format!("jump {i}").into())))))
}

#[test]
fn search_by_transcript_overrides_copy() {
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
