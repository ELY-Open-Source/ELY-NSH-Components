//! 1981 ChapterMarkers: generated from compose; renders and answers its checks.

use ely_nsh_media::{chapter_markers};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(chapter_markers().length(600.0).starts(vec![0.0, 120.0]).names(vec!["Intro".into(), "Build".into()]).on_seek(move |s: &f64| said.set(format!("seek {s}").into())))))
}

#[test]
fn chapter_markers_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:BUILD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:seek 120").unwrap(), "missing {}; on screen: {:?}", "text:said:seek 120", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CM_EMPTY".into(), "QV0S0".into()), ("CM_LIST".into(), "QV1S0".into()), ("CM_LOADED".into(), "QV2S0".into()), ("CM_RAIL".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(chapter_markers().length(600.0).starts(vec![0.0, 120.0]).names(vec!["Intro".into(), "Build".into()]).on_seek(move |s: &f64| said.set(format!("seek {s}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(chapter_markers().length(600.0).starts(vec![0.0, 120.0]).names(vec!["Intro".into(), "Build".into()]).on_seek(move |s: &f64| said.set(format!("seek {s}").into())))))
}

#[test]
fn chapter_markers_overrides_copy() {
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
