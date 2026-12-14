//! 1375 PlaylistHeader: generated from compose; renders and answers its checks.

use ely_nsh_audio::{playlist_header};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(playlist_header().name("Late Shift").about("By Ana").facts(vec!["24".into(), "1 h 32 min".into(), "312".into()]).on_action(move |k: &u32| said.set(format!("key {k}").into())))))
}

#[test]
fn playlist_header_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SHUFFLE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:key 1").unwrap(), "missing {}; on screen: {:?}", "text:said:key 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PL_FACTS".into(), "QV0S0".into()), ("PL_KEYS".into(), "QV1S0 | QV1S1".into()), ("PL_KEYS_LABEL".into(), "QV2S0".into()), ("PL_NO_COVER".into(), "QV3S0".into()), ("PL_TERMS".into(), "QV4S0 | QV4S1 | QV4S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(playlist_header().name("Late Shift").about("By Ana").facts(vec!["24".into(), "1 h 32 min".into(), "312".into()]).on_action(move |k: &u32| said.set(format!("key {k}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(playlist_header().name("Late Shift").about("By Ana").facts(vec!["24".into(), "1 h 32 min".into(), "312".into()]).on_action(move |k: &u32| said.set(format!("key {k}").into())))))
}

#[test]
fn playlist_header_overrides_copy() {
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
