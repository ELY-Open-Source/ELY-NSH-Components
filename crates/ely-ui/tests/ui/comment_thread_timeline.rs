//! 1466 CommentThreadTimeline: generated from compose; renders and answers its checks.

use ely_nsh_video::{comment_thread_timeline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(comment_thread_timeline().duration(120.0).marks(vec![12.0]).authors(vec!["Ana".into()]).comments(vec!["Hold this shot longer.".into()]).times(vec!["9:40".into()]).on_resolve(move || said.set("resolve".into())))))
}

#[test]
fn comment_thread_timeline_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/hold this shot/i").unwrap(), "missing {}; on screen: {:?}", "text:/hold this shot/i", app.screen().texts());
    app.press("text:RESOLVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:resolve").unwrap(), "missing {}; on screen: {:?}", "text:said:resolve", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CO_LOADED".into(), "QV0S0".into()), ("CO_RAIL".into(), "QV1S0".into()), ("CO_THREAD".into(), "QV2S0".into()), ("CO_WORDS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4 | QV3S5 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(comment_thread_timeline().duration(120.0).marks(vec![12.0]).authors(vec!["Ana".into()]).comments(vec!["Hold this shot longer.".into()]).times(vec!["9:40".into()]).on_resolve(move || said.set("resolve".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(comment_thread_timeline().duration(120.0).marks(vec![12.0]).authors(vec!["Ana".into()]).comments(vec!["Hold this shot longer.".into()]).times(vec!["9:40".into()]).on_resolve(move || said.set("resolve".into())))))
}

#[test]
fn comment_thread_timeline_overrides_copy() {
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
