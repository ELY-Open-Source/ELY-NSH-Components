//! 1868 CommentList: generated from compose; renders and answers its checks.

use ely_nsh_social::{comment_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(comment_list().comments(vec!["Nice".into()]).authors(vec!["Mara".into()]).times(vec!["1 h".into()]).total(1).on_sort(move |i: &u32| said.set(format!("sort {i}").into())))))
}

#[test]
fn comment_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NEWEST").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sort 1").unwrap(), "missing {}; on screen: {:?}", "text:said:sort 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CM_COUNT".into(), "QV0S0 {n}".into()), ("CM_LABEL".into(), "QV1S0".into()), ("CM_ORDER".into(), "QV2S0".into()), ("CM_ORDERS".into(), "QV3S0 | QV3S1".into()), ("CM_WORDS".into(), "QV4S0 | QV4S1 | QV4S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(comment_list().comments(vec!["Nice".into()]).authors(vec!["Mara".into()]).times(vec!["1 h".into()]).total(1).on_sort(move |i: &u32| said.set(format!("sort {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(comment_list().comments(vec!["Nice".into()]).authors(vec!["Mara".into()]).times(vec!["1 h".into()]).total(1).on_sort(move |i: &u32| said.set(format!("sort {i}").into())))))
}

#[test]
fn comment_list_overrides_copy() {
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
