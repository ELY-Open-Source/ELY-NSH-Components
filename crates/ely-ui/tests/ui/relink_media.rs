//! 1439 RelinkMedia: generated from compose; renders and answers its checks.

use ely_nsh_video::{relink_media};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(relink_media().missing(vec!["A003.mov".into()]).folder("/Volumes/Raid").on_relink(move || said.set("relink".into())))))
}

#[test]
fn relink_media_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:A003.mov").unwrap(), "missing {}; on screen: {:?}", "text:A003.mov", app.screen().texts());
    app.press("text:RELINK ALL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:relink").unwrap(), "missing {}; on screen: {:?}", "text:said:relink", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RM_FOLDER".into(), "QV0S0".into()), ("RM_HEADING".into(), "QV1S0 {n}".into()), ("RM_JUMP".into(), "QV2S0 {field}".into()), ("RM_LABEL".into(), "QV3S0".into()), ("RM_PLACEHOLDER".into(), "QV4S0".into()), ("RM_RELINK".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(relink_media().missing(vec!["A003.mov".into()]).folder("/Volumes/Raid").on_relink(move || said.set("relink".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(relink_media().missing(vec!["A003.mov".into()]).folder("/Volumes/Raid").on_relink(move || said.set("relink".into())))))
}

#[test]
fn relink_media_overrides_copy() {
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
