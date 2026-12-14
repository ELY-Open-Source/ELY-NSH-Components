//! 2145 ClanPanel: generated from compose; renders and answers its checks.

use ely_nsh_game::{clan_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(clan_panel().name("Iron Fen").tag("FEN").online(3).on_leave(move || said.set("leave".into())))))
}

#[test]
fn clan_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LEAVE CLAN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:leave").unwrap(), "missing {}; on screen: {:?}", "text:said:leave", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CL_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("CL_EMPTY".into(), "QV1S0".into()), ("CL_INVITE".into(), "QV2S0".into()), ("CL_LEAVE".into(), "QV3S0".into()), ("CL_LESS".into(), "QV4S0".into()), ("CL_MORE".into(), "QV5S0".into()), ("CL_ONLINE".into(), "QV6S0 {n} {total}".into()), ("CL_ROSTER".into(), "QV7S0".into()), ("CL_SORT".into(), "QV8S0 {column}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(clan_panel().name("Iron Fen").tag("FEN").online(3).on_leave(move || said.set("leave".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(clan_panel().name("Iron Fen").tag("FEN").online(3).on_leave(move || said.set("leave".into())))))
}

#[test]
fn clan_panel_overrides_copy() {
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
