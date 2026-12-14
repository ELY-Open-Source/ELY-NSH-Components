//! 1168 ReviewComment: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{review_comment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(review_comment().path("a.rs").code("let x = 1;\nlet y = 2;").marked(vec![2]).authors(vec!["Ada".into()]).comments(vec!["Rename y".into()]).times(vec!["1h".into()]).on_resolve(move || said.set("resolved".into())))))
}

#[test]
fn review_comment_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RESOLVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:resolved").unwrap(), "missing {}; on screen: {:?}", "text:said:resolved", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RC_COPY".into(), "QV0S0".into()), ("RC_LINES".into(), "QV1S0 {from} {to}".into()), ("RC_THREAD".into(), "QV2S0".into()), ("RC_TITLE".into(), "QV3S0".into()), ("RC_WORDS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 | QV4S5 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(review_comment().path("a.rs").code("let x = 1;\nlet y = 2;").marked(vec![2]).authors(vec!["Ada".into()]).comments(vec!["Rename y".into()]).times(vec!["1h".into()]).on_resolve(move || said.set("resolved".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(review_comment().path("a.rs").code("let x = 1;\nlet y = 2;").marked(vec![2]).authors(vec!["Ada".into()]).comments(vec!["Rename y".into()]).times(vec!["1h".into()]).on_resolve(move || said.set("resolved".into())))))
}

#[test]
fn review_comment_overrides_copy() {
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
