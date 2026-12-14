//! 1224 SqlEditor: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{sql_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(sql_editor().value("select 1;").connection("pg://local").history(vec!["select now();".into()]).on_run(move |q: &String| said.set(format!("run {q}").into())))))
}

#[test]
fn sql_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RUN SQL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:run select 1;").unwrap(), "missing {}; on screen: {:?}", "text:said:run select 1;", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SQ_CHECKED".into(), "QV0S0 {item}".into()), ("SQ_EDITOR_WORDS".into(), "QV1S0 {line} {col} | QV1S1 | QV1S2 | QV1S3".into()), ("SQ_FILE".into(), "QV2S0".into()), ("SQ_ITEMS".into(), "QV3S0 | QV3S1".into()), ("SQ_LABEL".into(), "QV4S0".into()), ("SQ_RECENT".into(), "QV5S0".into()), ("SQ_RUN".into(), "QV6S0".into()), ("SQ_STATUS".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(sql_editor().value("select 1;").connection("pg://local").history(vec!["select now();".into()]).on_run(move |q: &String| said.set(format!("run {q}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(sql_editor().value("select 1;").connection("pg://local").history(vec!["select now();".into()]).on_run(move |q: &String| said.set(format!("run {q}").into())))))
}

#[test]
fn sql_editor_overrides_copy() {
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
