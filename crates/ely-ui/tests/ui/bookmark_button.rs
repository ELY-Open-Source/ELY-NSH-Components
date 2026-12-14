//! 1880 BookmarkButton: generated from compose; renders and answers its checks.

use ely_nsh_social::{bookmark_button};
use nsh_core::prelude::*;

use crate::start_on;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bookmark_button().collections(vec!["Recipes".into()]).on_save(move |v: &bool| said.set(format!("save {v}").into())))))
}

#[test]
fn bookmark_button_answers_its_checks() {
    let (mut app, _) = start_on::<Probe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    app.pause_clock().unwrap();
    app.press("text:SAVE").unwrap();
    app.run_for(std::time::Duration::from_millis(200)).unwrap();
    assert!(app.screen().matches("text:said:save true").unwrap(), "missing {}; on screen: {:?}", "text:said:save true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BB_DISMISS".into(), "QV0S0".into()), ("BB_MORE".into(), "QV1S0".into()), ("BB_NOTICE".into(), "QV2S0".into()), ("BB_SAVE".into(), "QV3S0".into()), ("BB_SAVED".into(), "QV4S0".into()), ("BB_UNDO".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bookmark_button().collections(vec!["Recipes".into()]).on_save(move |v: &bool| said.set(format!("save {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bookmark_button().collections(vec!["Recipes".into()]).on_save(move |v: &bool| said.set(format!("save {v}").into())))))
}

#[test]
fn bookmark_button_overrides_copy() {
    let mut pre_app = crate::start_bare::<PreCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    pre_app.pause_clock().unwrap();
    let pre = crate::screen_texts(&pre_app);
    let mut live = crate::start_bare::<LiveCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    live.pause_clock().unwrap();
    let before = crate::screen_texts(&live);
    live.press_key("ctrl+shift+f12").unwrap();
    assert!(live.settle(), "the app never settled");
    let after = crate::screen_texts(&live);
    assert_eq!(after, pre, "live override diverged from pre-set mount");
    assert_ne!(after, before, "overriding copy did not change visible text");
    assert!(after.iter().any(|t| t.to_uppercase().contains("QV")), "missing override token on screen: {after:?}");
}
