//! 1977 VideoWatchPage: generated from compose; renders and answers its checks.

use ely_nsh_media::{video_watch_page};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(video_watch_page().title("Kites").channel("Sky").on_subscribe(move || said.set("subscribe".into())))))
}

#[test]
fn video_watch_page_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SUBSCRIBE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:subscribe").unwrap(), "missing {}; on screen: {:?}", "text:said:subscribe", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WP_COUNT".into(), "QV0S0 {n}".into()), ("WP_CURRENT".into(), "QV1S0".into()), ("WP_LESS".into(), "QV2S0".into()), ("WP_MORE".into(), "QV3S0".into()), ("WP_NEXT".into(), "QV4S0".into()), ("WP_PLAYER".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4 | QV5S5 | QV5S6 | QV5S7 | QV5S8 | QV5S9 | QV5S10 | QV5S11 | QV5S12".into()), ("WP_SUBSCRIBE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(video_watch_page().title("Kites").channel("Sky").on_subscribe(move || said.set("subscribe".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(video_watch_page().title("Kites").channel("Sky").on_subscribe(move || said.set("subscribe".into())))))
}

#[test]
fn video_watch_page_overrides_copy() {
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
