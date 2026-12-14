//! 2601 ArenaVote: generated from compose; renders and answers its checks.

use ely_nsh_ai::{arena_vote};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(arena_vote().prompt("Name a cat").answers(vec!["Miso".into(), "Cat".into()]).models(vec!["Atlas".into(), "Lumen".into()]).on_vote(move |i: &u32| said.set(format!("vote {i}").into())))))
}

#[test]
fn arena_vote_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:A").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:vote 0").unwrap(), "missing {}; on screen: {:?}", "text:said:vote 0", app.screen().texts());
    assert!(app.screen().matches("text:/^Lumen$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Lumen$/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AV_SIDES".into(), "QV0S0 | QV0S1".into()), ("AV_VOTE".into(), "QV1S0".into()), ("AV_VOTES".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("AV_YOU".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(arena_vote().prompt("Name a cat").answers(vec!["Miso".into(), "Cat".into()]).models(vec!["Atlas".into(), "Lumen".into()]).on_vote(move |i: &u32| said.set(format!("vote {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(arena_vote().prompt("Name a cat").answers(vec!["Miso".into(), "Cat".into()]).models(vec!["Atlas".into(), "Lumen".into()]).on_vote(move |i: &u32| said.set(format!("vote {i}").into())))))
}

#[test]
fn arena_vote_overrides_copy() {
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
