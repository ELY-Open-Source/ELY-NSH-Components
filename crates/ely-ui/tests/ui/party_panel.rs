//! 2129 PartyPanel: generated from compose; renders and answers its checks.

use ely_nsh_game::{party_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(party_panel().members(vec!["Ana".into(), "Bo".into()]).room(4).on_invite(move || said.set("invite".into())))))
}

#[test]
fn party_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:LEADER").unwrap(), "missing {}; on screen: {:?}", "text:LEADER", app.screen().texts());
    app.press("text:INVITE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:invite").unwrap(), "missing {}; on screen: {:?}", "text:said:invite", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PP_COUNT".into(), "QV0S0 {n} {max}".into()), ("PP_INVITE".into(), "QV1S0".into()), ("PP_LEADER".into(), "QV2S0".into()), ("PP_LEAVE".into(), "QV3S0".into()), ("PP_STATUS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("PP_TITLE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(party_panel().members(vec!["Ana".into(), "Bo".into()]).room(4).on_invite(move || said.set("invite".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(party_panel().members(vec!["Ana".into(), "Bo".into()]).room(4).on_invite(move || said.set("invite".into())))))
}

#[test]
fn party_panel_overrides_copy() {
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
