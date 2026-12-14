//! 1233 BackupRestore: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{backup_restore};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(backup_restore().names(vec!["nightly-1".into(), "nightly-2".into()]).times(vec!["1 Dec".into(), "2 Dec".into()]).sizes(vec!["2 GB".into(), "2 GB".into()]).schedule("02:00").on_restore(move |i: &u32| said.set(format!("restore {i}").into())))))
}

#[test]
fn backup_restore_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/nightly-1/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:RESTORE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:restore 0").unwrap(), "missing {}; on screen: {:?}", "text:said:restore 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BK_ASK".into(), "QV0S0".into()), ("BK_ASK_BODY".into(), "QV1S0".into()), ("BK_LABEL".into(), "QV2S0".into()), ("BK_LATEST".into(), "QV3S0".into()), ("BK_NO".into(), "QV4S0".into()), ("BK_NOW".into(), "QV5S0".into()), ("BK_SCHEDULE".into(), "QV6S0 {when}".into()), ("BK_YES".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(backup_restore().names(vec!["nightly-1".into(), "nightly-2".into()]).times(vec!["1 Dec".into(), "2 Dec".into()]).sizes(vec!["2 GB".into(), "2 GB".into()]).schedule("02:00").on_restore(move |i: &u32| said.set(format!("restore {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(backup_restore().names(vec!["nightly-1".into(), "nightly-2".into()]).times(vec!["1 Dec".into(), "2 Dec".into()]).sizes(vec!["2 GB".into(), "2 GB".into()]).schedule("02:00").on_restore(move |i: &u32| said.set(format!("restore {i}").into())))))
}

#[test]
fn backup_restore_overrides_copy() {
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
