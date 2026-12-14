//! 2138 VoiceChatIndicator: generated from compose; renders and answers its checks.

use ely_nsh_game::{voice_chat_indicator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(voice_chat_indicator().talking(vec!["Ana".into()]).channel("Team").on_mute(move |v: &bool| said.set(format!("mute {v}").into())))))
}

#[test]
fn voice_chat_indicator_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Mute voice").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mute true").unwrap(), "missing {}; on screen: {:?}", "text:said:mute true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VC_COUNT".into(), "QV0S0 {n}".into()), ("VC_MUTE".into(), "QV1S0".into()), ("VC_PUSH".into(), "QV2S0".into()), ("VC_UNMUTE".into(), "QV3S0".into()), ("VC_WORDS".into(), "QV4S0 {name} | QV4S1 {a} {b} | QV4S2 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(voice_chat_indicator().talking(vec!["Ana".into()]).channel("Team").on_mute(move |v: &bool| said.set(format!("mute {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(voice_chat_indicator().talking(vec!["Ana".into()]).channel("Team").on_mute(move |v: &bool| said.set(format!("mute {v}").into())))))
}

#[test]
fn voice_chat_indicator_overrides_copy() {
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
