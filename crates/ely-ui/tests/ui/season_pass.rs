//! 2144 SeasonPass: generated from compose; renders and answers its checks.

use ely_nsh_game::{season_pass};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(season_pass().season("Ember").level(14).on_upgrade(move || said.set("upgrade".into())))))
}

#[test]
fn season_pass_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:UPGRADE PASS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:upgrade").unwrap(), "missing {}; on screen: {:?}", "text:said:upgrade", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SP_CHALLENGES".into(), "QV0S0".into()), ("SP_ENDS".into(), "QV1S0".into()), ("SP_LEVEL".into(), "QV2S0 {n}".into()), ("SP_NONE".into(), "QV3S0".into()), ("SP_OVER".into(), "QV4S0".into()), ("SP_OWNED".into(), "QV5S0".into()), ("SP_PERCENT".into(), "QV6S0 {value}".into()), ("SP_UNITS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3".into()), ("SP_UPGRADE".into(), "QV8S0".into()), ("SP_XP".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(season_pass().season("Ember").level(14).on_upgrade(move || said.set("upgrade".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(season_pass().season("Ember").level(14).on_upgrade(move || said.set("upgrade".into())))))
}

#[test]
fn season_pass_overrides_copy() {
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
