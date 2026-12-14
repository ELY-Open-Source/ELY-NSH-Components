//! 1344 TagFilter: generated from compose; renders and answers its checks.

use ely_nsh_audio::{tag_filter};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tag_filter().tags(vec!["Drums".into(), "Vocal".into()]).chosen(vec!["Drums".into()]).matches(42).on_clear(move || said.set("clear".into())))))
}

#[test]
fn tag_filter_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/42/").unwrap(), "missing {}; on screen: {:?}", "text:/42/", app.screen().texts());
    app.press("text:CLEAR TAGS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:clear").unwrap(), "missing {}; on screen: {:?}", "text:said:clear", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TF_ADD".into(), "QV0S0".into()), ("TF_CLEAR".into(), "QV1S0".into()), ("TF_COUNT".into(), "QV2S0 {n}".into()), ("TF_HINT".into(), "QV3S0".into()), ("TF_MINE".into(), "QV4S0".into()), ("TF_REMOVE".into(), "QV5S0 {tag}".into()), ("TF_TAGS".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tag_filter().tags(vec!["Drums".into(), "Vocal".into()]).chosen(vec!["Drums".into()]).matches(42).on_clear(move || said.set("clear".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tag_filter().tags(vec!["Drums".into(), "Vocal".into()]).chosen(vec!["Drums".into()]).matches(42).on_clear(move || said.set("clear".into())))))
}

#[test]
fn tag_filter_overrides_copy() {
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
