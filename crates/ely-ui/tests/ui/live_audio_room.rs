//! 2008 LiveAudioRoom: generated from compose; renders and answers its checks.

use ely_nsh_media::{live_audio_room};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(live_audio_room().topic("Reefs").speakers(vec!["Ana".into()]).statuses(vec![0]).on_leave(move || said.set("leave".into())))))
}

#[test]
fn live_audio_room_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LEAVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:leave").unwrap(), "missing {}; on screen: {:?}", "text:said:leave", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LR_HAND".into(), "QV0S0".into()), ("LR_LEAVE".into(), "QV1S0".into()), ("LR_LISTENERS".into(), "QV2S0".into()), ("LR_LIVE".into(), "QV3S0".into()), ("LR_MORE".into(), "QV4S0 {n}".into()), ("LR_OVERFLOW".into(), "QV5S0 {n}".into()), ("LR_STAGE".into(), "QV6S0".into()), ("LR_STAGE_WORDS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3 | QV7S4 {n} | QV7S5 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(live_audio_room().topic("Reefs").speakers(vec!["Ana".into()]).statuses(vec![0]).on_leave(move || said.set("leave".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(live_audio_room().topic("Reefs").speakers(vec!["Ana".into()]).statuses(vec![0]).on_leave(move || said.set("leave".into())))))
}

#[test]
fn live_audio_room_overrides_copy() {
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
