//! 1986 ShortsFeed: generated from compose; renders and answers its checks.

use ely_nsh_media::{shorts_feed};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(shorts_feed().srcs(vec!["a.mp4".into(), "b.mp4".into()]).on_page(move |i: &u32| said.set(format!("page {i}").into())))))
}

#[test]
fn shorts_feed_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Next short").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:page 1").unwrap(), "missing {}; on screen: {:?}", "text:said:page 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SH_ACTIONS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("SH_NEXT".into(), "QV1S0".into()), ("SH_PAGE".into(), "QV2S0 {n} {total}".into()), ("SH_PAGES".into(), "QV3S0".into()), ("SH_PLAYER".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 | QV4S5 | QV4S6 | QV4S7 | QV4S8 | QV4S9 | QV4S10 | QV4S11 | QV4S12".into()), ("SH_PREVIOUS".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(shorts_feed().srcs(vec!["a.mp4".into(), "b.mp4".into()]).on_page(move |i: &u32| said.set(format!("page {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(shorts_feed().srcs(vec!["a.mp4".into(), "b.mp4".into()]).on_page(move |i: &u32| said.set(format!("page {i}").into())))))
}

#[test]
fn shorts_feed_overrides_copy() {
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
