//! 2005 AudiobookPlayer: generated from compose; renders and answers its checks.

use ely_nsh_media::{audiobook_player};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(audiobook_player().title("Sea Wolf").length(1200.0).on_play(move |v: &bool| said.set(format!("play {v}").into())))))
}

#[test]
fn audiobook_player_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Play").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:play true").unwrap(), "missing {}; on screen: {:?}", "text:said:play true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AU_BOOK".into(), "QV0S0".into()), ("AU_FORMAT".into(), "QV1S0 {value}".into()), ("AU_KEYS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4 | QV2S5 | QV2S6 | QV2S7".into()), ("AU_LOADED".into(), "QV3S0".into()), ("AU_MISSING".into(), "QV4S0".into()), ("AU_RAIL".into(), "QV5S0".into()), ("AU_READ_BY".into(), "QV6S0 {name}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(audiobook_player().title("Sea Wolf").length(1200.0).on_play(move |v: &bool| said.set(format!("play {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(audiobook_player().title("Sea Wolf").length(1200.0).on_play(move |v: &bool| said.set(format!("play {v}").into())))))
}

#[test]
fn audiobook_player_overrides_copy() {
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
