//! 1496 GuestInvite: generated from compose; renders and answers its checks.

use ely_nsh_video::{guest_invite};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(guest_invite().link("https://live.example/join/h3"))))
}

#[test]
fn guest_invite_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SCAN TO JOIN GREEN ROOM").unwrap(), "missing {}; on screen: {:?}", "text:SCAN TO JOIN GREEN ROOM", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GI_BODY".into(), "QV0S0".into()), ("GI_CODE".into(), "QV1S0".into()), ("GI_COPY".into(), "QV2S0".into()), ("GI_SCAN".into(), "QV3S0".into()), ("GI_TITLE".into(), "QV4S0".into()), ("GI_WORDS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4 | QV5S5 | QV5S6 {n} | QV5S7 | QV5S8 | QV5S9 | QV5S10 {email}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(guest_invite().link("https://live.example/join/h3"))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(guest_invite().link("https://live.example/join/h3"))))
}

#[test]
fn guest_invite_overrides_copy() {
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
