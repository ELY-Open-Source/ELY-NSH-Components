//! 0964 DiscussionBoard: generated from compose; renders and answers its checks.

use ely_nsh_education::{discussion_board};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(discussion_board().topic("Is Pluto a planet?").authors(vec!["Lina".into()]).posts(vec!["No, a dwarf planet.".into()]).times(vec!["2 h".into()]).on_sort(move |i: &u32| said.set(format!("sort {i}").into()))))
}

#[test]
fn discussion_board_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:No, a dwarf planet.").unwrap(), "missing {}; on screen: {:?}", "text:No, a dwarf planet.", app.screen().texts());
    app.press("text:MOST REPLIES").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sort 1").unwrap(), "missing {}; on screen: {:?}", "text:said:sort 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DB_COMPOSER".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 {n} {max} | QV0S4".into()), ("DB_FRESH".into(), "QV1S0 {n}".into()), ("DB_LABEL".into(), "QV2S0".into()), ("DB_MORE".into(), "QV3S0".into()), ("DB_ORDERS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("DB_PLACEHOLDER".into(), "QV5S0".into()), ("DB_REPLY".into(), "QV6S0".into()), ("DB_SORT".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(discussion_board().topic("Is Pluto a planet?").authors(vec!["Lina".into()]).posts(vec!["No, a dwarf planet.".into()]).times(vec!["2 h".into()]).on_sort(move |i: &u32| said.set(format!("sort {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(discussion_board().topic("Is Pluto a planet?").authors(vec!["Lina".into()]).posts(vec!["No, a dwarf planet.".into()]).times(vec!["2 h".into()]).on_sort(move |i: &u32| said.set(format!("sort {i}").into()))))
}

#[test]
fn discussion_board_overrides_copy() {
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
