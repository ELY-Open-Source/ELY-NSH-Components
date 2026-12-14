//! 1865 PollPost: generated from compose; renders and answers its checks.

use ely_nsh_social::{poll_post};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(poll_post().question("Lunch?").options(vec!["Noodles".into(), "Tacos".into()]).votes(vec![3, 5]).on_vote(move |i: &u32| said.set(format!("vote {i}").into())))))
}

#[test]
fn poll_post_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TACOS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:vote 1").unwrap(), "missing {}; on screen: {:?}", "text:said:vote 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PP_CHOOSE".into(), "QV0S0".into()), ("PP_MINE".into(), "QV1S0 {option}".into()), ("PP_SHARE".into(), "QV2S0 {value}".into()), ("PP_TOTAL".into(), "QV3S0 {n} {ends}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(poll_post().question("Lunch?").options(vec!["Noodles".into(), "Tacos".into()]).votes(vec![3, 5]).on_vote(move |i: &u32| said.set(format!("vote {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(poll_post().question("Lunch?").options(vec!["Noodles".into(), "Tacos".into()]).votes(vec![3, 5]).on_vote(move |i: &u32| said.set(format!("vote {i}").into())))))
}

#[test]
fn poll_post_overrides_copy() {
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
