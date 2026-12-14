//! 1163 CommitList: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{commit_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(commit_list().messages(vec!["Fix build".into(), "Add tree".into()]).authors(vec!["Ada".into(), "Lin".into()]).hashes(vec!["a1b2".into(), "c3d4".into()]).times(vec!["2h".into(), "1d".into()]).on_more(move || said.set("more".into())))))
}

#[test]
fn commit_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LOAD MORE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:more").unwrap(), "missing {}; on screen: {:?}", "text:said:more", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CM_CLEAR".into(), "QV0S0".into()), ("CM_DETAIL".into(), "QV1S0 {author} {hash}".into()), ("CM_FIND".into(), "QV2S0".into()), ("CM_FIND_HINT".into(), "QV3S0".into()), ("CM_HEAD".into(), "QV4S0".into()), ("CM_LABEL".into(), "QV5S0".into()), ("CM_MORE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(commit_list().messages(vec!["Fix build".into(), "Add tree".into()]).authors(vec!["Ada".into(), "Lin".into()]).hashes(vec!["a1b2".into(), "c3d4".into()]).times(vec!["2h".into(), "1d".into()]).on_more(move || said.set("more".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(commit_list().messages(vec!["Fix build".into(), "Add tree".into()]).authors(vec!["Ada".into(), "Lin".into()]).hashes(vec!["a1b2".into(), "c3d4".into()]).times(vec!["2h".into(), "1d".into()]).on_more(move || said.set("more".into())))))
}

#[test]
fn commit_list_overrides_copy() {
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
