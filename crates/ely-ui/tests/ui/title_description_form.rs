//! 2016 TitleDescriptionForm: generated from compose; renders and answers its checks.

use ely_nsh_media::{title_description_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(title_description_form().max(100))))
}

#[test]
fn title_description_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE DETAILS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Enter a title").unwrap(), "missing {}; on screen: {:?}", "text:Enter a title", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TD_CLEAR".into(), "QV0S0".into()), ("TD_DESCRIPTION".into(), "QV1S0".into()), ("TD_DESCRIPTION_HINT".into(), "QV2S0".into()), ("TD_FIELDS".into(), "QV3S0 | QV3S1".into()), ("TD_FORM".into(), "QV4S0".into()), ("TD_JUMP".into(), "QV5S0 {field}".into()), ("TD_MISSING".into(), "QV6S0 {n}".into()), ("TD_NEEDS".into(), "QV7S0 | QV7S1".into()), ("TD_SAVE".into(), "QV8S0".into()), ("TD_TITLE".into(), "QV9S0".into()), ("TD_TITLE_HINT".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(title_description_form().max(100))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(title_description_form().max(100))))
}

#[test]
fn title_description_form_overrides_copy() {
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
