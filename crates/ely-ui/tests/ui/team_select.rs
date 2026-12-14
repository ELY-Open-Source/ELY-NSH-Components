//! 2133 TeamSelect: generated from compose; renders and answers its checks.

use ely_nsh_game::{team_select};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(team_select().teams(vec!["Red".into(), "Blue".into()]).rosters(vec![vec!["Ana".into()], vec![]]).room(5).on_join(move |i: &u32| said.set(format!("join {i}").into())))))
}

#[test]
fn team_select_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:JOIN TEAM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:join 1").unwrap(), "missing {}; on screen: {:?}", "text:said:join 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TM_BALANCE".into(), "QV0S0".into()), ("TM_EMPTY".into(), "QV1S0".into()), ("TM_HERE".into(), "QV2S0".into()), ("TM_JOIN".into(), "QV3S0".into()), ("TM_PLAYERS".into(), "QV4S0".into()), ("TM_ROOM".into(), "QV5S0 {n} {max}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(team_select().teams(vec!["Red".into(), "Blue".into()]).rosters(vec![vec!["Ana".into()], vec![]]).room(5).on_join(move |i: &u32| said.set(format!("join {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(team_select().teams(vec!["Red".into(), "Blue".into()]).rosters(vec![vec!["Ana".into()], vec![]]).room(5).on_join(move |i: &u32| said.set(format!("join {i}").into())))))
}

#[test]
fn team_select_overrides_copy() {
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
