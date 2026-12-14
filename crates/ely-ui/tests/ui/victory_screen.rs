//! 2106 VictoryScreen: generated from compose; renders and answers its checks.

use ely_nsh_game::{victory_screen};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(victory_screen().rank(4).xp(60.0).gained(320).on_continue(move || said.set("go".into())))))
}

#[test]
fn victory_screen_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CONTINUE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:go").unwrap(), "missing {}; on screen: {:?}", "text:said:go", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VS_CONTINUE".into(), "QV0S0".into()), ("VS_HEADLINE".into(), "QV1S0".into()), ("VS_NONE".into(), "QV2S0".into()), ("VS_OF".into(), "QV3S0 {n} {total}".into()), ("VS_PERCENT".into(), "QV4S0 {value}".into()), ("VS_RANK".into(), "QV5S0".into()), ("VS_REWARDS".into(), "QV6S0".into()), ("VS_STEP".into(), "QV7S0 {n} {total}".into()), ("VS_TITLE".into(), "QV8S0".into()), ("VS_XP".into(), "QV9S0 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(victory_screen().rank(4).xp(60.0).gained(320).on_continue(move || said.set("go".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(victory_screen().rank(4).xp(60.0).gained(320).on_continue(move || said.set("go".into())))))
}

#[test]
fn victory_screen_overrides_copy() {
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
