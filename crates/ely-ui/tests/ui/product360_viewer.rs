//! 0605 Product360Viewer: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{product360_viewer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(product360_viewer().title("LAMP").frames(vec!["a.png".into(), "b.png".into(), "c.png".into(), "d.png".into()]).on_turn(move |i: &u32| said.set(format!("turn {i}").into()))))
}

#[test]
fn product360_viewer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = nsh_core::platform::Os::MacOs).unwrap();
    assert!(app.screen().matches("label:Rotate product view").unwrap(), "missing {}; on screen: {:?}", "label:Rotate product view", app.screen().texts());
    app.press_key("tab").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press_key("right").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:turn 1").unwrap(), "missing {}; on screen: {:?}", "text:said:turn 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("P3_ANGLE".into(), "QV0S0 {deg}".into()), ("P3_NO_PHOTO".into(), "QV1S0".into()), ("P3_TURN".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(product360_viewer().title("LAMP").frames(vec!["a.png".into(), "b.png".into(), "c.png".into(), "d.png".into()]).on_turn(move |i: &u32| said.set(format!("turn {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(product360_viewer().title("LAMP").frames(vec!["a.png".into(), "b.png".into(), "c.png".into(), "d.png".into()]).on_turn(move |i: &u32| said.set(format!("turn {i}").into()))))
}

#[test]
fn product360_viewer_overrides_copy() {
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
