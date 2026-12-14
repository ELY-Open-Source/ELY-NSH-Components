//! 0600 ReviewList: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{review_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(review_list().authors(vec!["ANA".into(), "BO".into()]).texts(vec!["OK".into(), "GREAT".into()]).stars(vec![3, 5]).dates(vec!["APR 2".into(), "APR 1".into()]).on_sort(move |i: &u32| said.set(format!("sort {i}").into()))))
}

#[test]
fn review_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ANA").unwrap(), "missing {}; on screen: {:?}", "text:ANA", app.screen().texts());
    app.press("text:HIGHEST RATED").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sort 1").unwrap(), "missing {}; on screen: {:?}", "text:said:sort 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RL_MORE".into(), "QV0S0".into()), ("RL_SORT".into(), "QV1S0".into()), ("RL_SORTS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("RL_STARS".into(), "QV3S0 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(review_list().authors(vec!["ANA".into(), "BO".into()]).texts(vec!["OK".into(), "GREAT".into()]).stars(vec![3, 5]).dates(vec!["APR 2".into(), "APR 1".into()]).on_sort(move |i: &u32| said.set(format!("sort {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(review_list().authors(vec!["ANA".into(), "BO".into()]).texts(vec!["OK".into(), "GREAT".into()]).stars(vec![3, 5]).dates(vec!["APR 2".into(), "APR 1".into()]).on_sort(move |i: &u32| said.set(format!("sort {i}").into()))))
}

#[test]
fn review_list_overrides_copy() {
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
